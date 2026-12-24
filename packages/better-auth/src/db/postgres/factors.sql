CREATE TABLE "twoFactor" (
 id text PRIMARY KEY CHECK (auth_v7(id)),
 "userId" text NOT NULL UNIQUE REFERENCES "user" ON DELETE CASCADE,
 secret bytea NOT NULL,
 "backupCodes" text NOT NULL,
 verified boolean NOT NULL DEFAULT false,
 "failedVerificationCount" bigint NOT NULL DEFAULT 0,
 "lockedUntil" bigint
);
-- next
CREATE TRIGGER factor_owner BEFORE INSERT ON "twoFactor"
 FOR EACH ROW EXECUTE FUNCTION auth_human();
-- next
CREATE TRIGGER fixed_factor BEFORE UPDATE OF "userId" ON "twoFactor"
 FOR EACH ROW WHEN (NEW."userId"<>OLD."userId") EXECUTE FUNCTION auth_immutable();
-- next
CREATE TABLE factor_session (
 "sessionId" text PRIMARY KEY CHECK (auth_v7("sessionId")),
 "userId" text NOT NULL REFERENCES "user" ON DELETE CASCADE,
 FOREIGN KEY ("sessionId","userId") REFERENCES session(id,"userId")
  ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
-- next
CREATE TABLE factor_state (
 "userId" text PRIMARY KEY REFERENCES "twoFactor"("userId") ON DELETE CASCADE,
 "lastStep" bigint NOT NULL DEFAULT -1,
 "pendingSession" text,
 "pendingUntil" bigint,
 FOREIGN KEY ("pendingSession","userId") REFERENCES session(id,"userId")
  ON DELETE SET NULL ("pendingSession")
);
-- next
CREATE FUNCTION auth_clear_pending() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 UPDATE factor_state SET "pendingSession"=NULL,"pendingUntil"=NULL
 WHERE "pendingSession"=OLD.id;
 RETURN OLD;
END $$;
-- next
CREATE TRIGGER clear_pending BEFORE DELETE ON session
 FOR EACH ROW EXECUTE FUNCTION auth_clear_pending();
-- next
CREATE FUNCTION auth_require_factor() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 IF EXISTS (SELECT 1 FROM "user" WHERE id=NEW."userId" AND "twoFactorEnabled")
    AND NOT EXISTS (SELECT 1 FROM factor_session
                    WHERE "sessionId"=NEW.id AND "userId"=NEW."userId") THEN
  RAISE EXCEPTION 'Second factor required' USING ERRCODE='23514';
 END IF;
 RETURN NEW;
END $$;
-- next
CREATE TRIGGER require_factor BEFORE INSERT ON session
 FOR EACH ROW EXECUTE FUNCTION auth_require_factor();

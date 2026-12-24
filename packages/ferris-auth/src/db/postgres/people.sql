CREATE TRIGGER immutable_kind BEFORE UPDATE OF id,role ON "user"
 FOR EACH ROW WHEN (OLD.id<>NEW.id OR (NEW.role='virtual')<>(OLD.role='virtual'))
 EXECUTE FUNCTION auth_immutable();
-- next
CREATE FUNCTION auth_human() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 IF NOT EXISTS (SELECT 1 FROM "user" WHERE id=NEW."userId" AND role<>'virtual') THEN
  RAISE EXCEPTION 'Interactive identity required' USING ERRCODE='23514';
 END IF;
 RETURN NEW;
END $$;
-- next
CREATE TRIGGER account_owner BEFORE INSERT ON account
 FOR EACH ROW EXECUTE FUNCTION auth_human();
-- next
CREATE TRIGGER credential_owner BEFORE UPDATE OF "userId" ON account
 FOR EACH ROW WHEN (NEW."userId"<>OLD."userId") EXECUTE FUNCTION auth_immutable();
-- next
CREATE TRIGGER virtual_member BEFORE INSERT OR UPDATE OF role,"userId" ON member
 FOR EACH ROW WHEN (NEW.role<>'member') EXECUTE FUNCTION auth_human();
-- next
CREATE TRIGGER immutable_session BEFORE UPDATE OF id,"userId" ON session
 FOR EACH ROW EXECUTE FUNCTION auth_immutable();
-- next
CREATE TABLE auth_install (
 version text PRIMARY KEY CHECK (version='auth-v1'),
 "organizationId" text CHECK (auth_v7("organizationId"))
);
-- next
INSERT INTO auth_install(version) VALUES ('auth-v1');
-- next
CREATE VIEW auth_user AS SELECT u.*
 ,false AS "twoFactorEnabled" -- requires no-factor
 FROM "user" u;
-- next
CREATE VIEW human_member AS
 SELECT m.*, coalesce(m."organizationId"=i."organizationId",false) AS home
 FROM member m JOIN organization o ON o.id=m."organizationId"
 JOIN "user" u ON u.id=m."userId" CROSS JOIN auth_install i
 WHERE u.role IN ('user','admin','superadmin');

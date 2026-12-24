CREATE TABLE team (
 id text PRIMARY KEY CHECK (auth_v7(id)),
 "organizationId" text NOT NULL REFERENCES organization ON DELETE CASCADE,
 name text NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 64),
 "createdAt" bigint NOT NULL,
 "updatedAt" bigint NOT NULL,
 "memberCount" bigint NOT NULL DEFAULT 0 CHECK ("memberCount" >= 0)
);
-- next
CREATE UNIQUE INDEX team_name ON team ("organizationId",lower(name COLLATE "C"));
-- next
CREATE TABLE "teamMember" (
 id text PRIMARY KEY CHECK (auth_v7(id)),
 "teamId" text NOT NULL REFERENCES team ON DELETE CASCADE,
 "userId" text NOT NULL REFERENCES "user" ON DELETE CASCADE,
 "createdAt" bigint NOT NULL,
 "membershipKey" text UNIQUE,
 UNIQUE ("teamId","userId")
);
-- next
CREATE INDEX team_member_user ON "teamMember" ("userId");
-- next
CREATE FUNCTION auth_team_check() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 PERFORM 1 FROM team t JOIN member m ON m."organizationId"=t."organizationId"
 WHERE t.id=NEW."teamId" AND m."userId"=NEW."userId" FOR SHARE OF m;
 IF NOT FOUND THEN
  RAISE EXCEPTION 'Active membership required' USING ERRCODE='23514';
 END IF;
 RETURN NEW;
END $$;
-- next
CREATE TRIGGER team_check BEFORE INSERT ON "teamMember"
 FOR EACH ROW EXECUTE FUNCTION auth_team_check();
-- next
CREATE TRIGGER immutable_link BEFORE UPDATE ON "teamMember"
 FOR EACH ROW EXECUTE FUNCTION auth_immutable();
-- next
CREATE TRIGGER immutable_org BEFORE UPDATE OF "organizationId",id ON team
 FOR EACH ROW WHEN (NEW.id<>OLD.id OR NEW."organizationId"<>OLD."organizationId")
 EXECUTE FUNCTION auth_immutable();
-- next
CREATE FUNCTION auth_team_count() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 IF TG_OP='INSERT' THEN
  UPDATE team SET "memberCount"="memberCount"+1 WHERE id=NEW."teamId";
 ELSE
  UPDATE team SET "memberCount"="memberCount"-1 WHERE id=OLD."teamId";
 END IF;
 RETURN NULL;
END $$;
-- next
CREATE TRIGGER count_team AFTER INSERT OR DELETE ON "teamMember"
 FOR EACH ROW EXECUTE FUNCTION auth_team_count();
-- next
CREATE FUNCTION auth_clear_teams() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 IF TG_OP='DELETE' OR OLD.id<>NEW.id OR OLD."userId"<>NEW."userId"
    OR OLD."organizationId"<>NEW."organizationId" THEN
  DELETE FROM "teamMember" l USING team t WHERE l."teamId"=t.id
   AND l."userId"=OLD."userId" AND t."organizationId"=OLD."organizationId";
 END IF;
 RETURN NULL;
END $$;
-- next
CREATE TRIGGER clear_member_teams AFTER DELETE OR UPDATE OF id,"userId","organizationId"
 ON member FOR EACH ROW EXECUTE FUNCTION auth_clear_teams();

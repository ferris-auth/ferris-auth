-- plugin teams
CREATE TABLE team(
 id TEXT NOT NULL PRIMARY KEY,
 organizationId TEXT NOT NULL REFERENCES organization(id) ON DELETE CASCADE,
 name TEXT NOT NULL COLLATE NOCASE CHECK(length(trim(name)) BETWEEN 1 AND 64),
 createdAt INTEGER NOT NULL, updatedAt INTEGER NOT NULL,
 memberCount INTEGER NOT NULL DEFAULT 0 CHECK(memberCount>=0),
 UNIQUE(organizationId,name),
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(organizationId) IN ('text','null') AND length(CAST(organizationId AS BLOB))=36
   AND organizationId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(organizationId,'-',''))=32 AND replace(organizationId,'-','') NOT GLOB '*[^0-9a-f]*')
);
CREATE TABLE teamMember(
 id TEXT NOT NULL PRIMARY KEY,
 teamId TEXT NOT NULL REFERENCES team(id) ON DELETE CASCADE,
 userId TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
 createdAt INTEGER NOT NULL,
 membershipKey TEXT UNIQUE,
 UNIQUE(teamId,userId),
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(teamId) IN ('text','null') AND length(CAST(teamId AS BLOB))=36
   AND teamId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(teamId,'-',''))=32 AND replace(teamId,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(userId) IN ('text','null') AND length(CAST(userId AS BLOB))=36
   AND userId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(userId,'-',''))=32 AND replace(userId,'-','') NOT GLOB '*[^0-9a-f]*')
);
CREATE INDEX team_member_user ON teamMember(userId);
CREATE TRIGGER team_check BEFORE INSERT ON teamMember
 WHEN NOT EXISTS(SELECT 1 FROM team t JOIN member m ON m.organizationId=t.organizationId
 WHERE t.id=NEW.teamId AND m.userId=NEW.userId)
BEGIN
 SELECT RAISE(ABORT,'Invalid membership');
END;
CREATE TRIGGER immutable_link BEFORE UPDATE ON teamMember
BEGIN
 SELECT RAISE(ABORT,'Replace membership instead');
END;
CREATE TRIGGER immutable_org BEFORE UPDATE OF organizationId,id ON team
 WHEN NEW.id<>OLD.id OR NEW.organizationId<>OLD.organizationId
BEGIN
 SELECT RAISE(ABORT,'Team scope is immutable');
END;
CREATE TRIGGER clear_team AFTER DELETE ON team
BEGIN
 DELETE FROM teamMember WHERE teamId=OLD.id;
END;
CREATE TRIGGER clear_org_teams AFTER DELETE ON organization
BEGIN
 DELETE FROM team WHERE organizationId=OLD.id;
END;
CREATE TRIGGER clear_member_teams AFTER DELETE ON member
BEGIN
 DELETE FROM teamMember WHERE userId=OLD.userId AND teamId IN (SELECT id FROM team WHERE organizationId=OLD.organizationId); -- requires teams
END;
-- plugin strict
CREATE TRIGGER clear_moved_member AFTER UPDATE OF id,userId,organizationId ON member
 WHEN NEW.id<>OLD.id OR NEW.userId<>OLD.userId OR NEW.organizationId<>OLD.organizationId
BEGIN
 DELETE FROM teamMember WHERE userId=OLD.userId AND teamId IN (SELECT id FROM team WHERE organizationId=OLD.organizationId); -- requires teams
 DELETE FROM session WHERE userId=OLD.userId AND activeOrganizationId=OLD.organizationId;
 UPDATE apikey SET enabled=0 WHERE id IN (SELECT keyId FROM key_scope WHERE issuerId=OLD.userId AND organizationId=OLD.organizationId); -- requires api-key
END;
-- SQLite REPLACE may bypass delete triggers on the displaced membership.
CREATE TRIGGER replace_member BEFORE INSERT ON member
 WHEN EXISTS(SELECT 1 FROM member WHERE id=NEW.id OR
 (organizationId=NEW.organizationId AND userId=NEW.userId))
BEGIN
 SELECT RAISE(ABORT,'Update or remove membership explicitly');
END;
CREATE TRIGGER clear_user_memberships AFTER DELETE ON user
BEGIN
 DELETE FROM member WHERE userId=OLD.id;
END;

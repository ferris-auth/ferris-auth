-- plugin two-factor
CREATE TABLE factor_session(
 sessionId TEXT PRIMARY KEY NOT NULL REFERENCES session(id) ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
 userId TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
 CHECK(typeof(sessionId) IN ('text','null') AND length(CAST(sessionId AS BLOB))=36
   AND sessionId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(sessionId,'-',''))=32 AND replace(sessionId,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(userId) IN ('text','null') AND length(CAST(userId AS BLOB))=36
   AND userId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(userId,'-',''))=32 AND replace(userId,'-','') NOT GLOB '*[^0-9a-f]*')
);
-- plugin two-factor
CREATE TABLE factor_state(
 userId TEXT PRIMARY KEY NOT NULL REFERENCES twoFactor(userId) ON DELETE CASCADE,
 lastStep INTEGER NOT NULL DEFAULT -1,
 pendingSession TEXT REFERENCES session(id) ON DELETE SET NULL,
 pendingUntil INTEGER,
 CHECK(typeof(userId) IN ('text','null') AND length(CAST(userId AS BLOB))=36
   AND userId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(userId,'-',''))=32 AND replace(userId,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(pendingSession) IN ('text','null') AND length(CAST(pendingSession AS BLOB))=36
   AND pendingSession GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(pendingSession,'-',''))=32 AND replace(pendingSession,'-','') NOT GLOB '*[^0-9a-f]*')
);
-- plugin api-key
CREATE TABLE key_scope(
 keyId TEXT PRIMARY KEY NOT NULL REFERENCES apikey(id) ON DELETE CASCADE,
 organizationId TEXT NOT NULL REFERENCES organization(id) ON DELETE CASCADE,
 issuerId TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
 windowStart INTEGER,
 CHECK(typeof(keyId) IN ('text','null') AND length(CAST(keyId AS BLOB))=36
   AND keyId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(keyId,'-',''))=32 AND replace(keyId,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(organizationId) IN ('text','null') AND length(CAST(organizationId AS BLOB))=36
   AND organizationId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(organizationId,'-',''))=32 AND replace(organizationId,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(issuerId) IN ('text','null') AND length(CAST(issuerId AS BLOB))=36
   AND issuerId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(issuerId,'-',''))=32 AND replace(issuerId,'-','') NOT GLOB '*[^0-9a-f]*')
);
-- plugin api-key
CREATE INDEX key_issuer ON key_scope(issuerId,organizationId);
-- plugin two-factor
CREATE TRIGGER clear_proof AFTER DELETE ON session
BEGIN
 DELETE FROM factor_session WHERE sessionId=OLD.id;
 UPDATE factor_state SET pendingSession=NULL,pendingUntil=NULL WHERE pendingSession=OLD.id;
END;
-- plugin two-factor
CREATE TRIGGER clear_factor AFTER DELETE ON twoFactor
BEGIN
 DELETE FROM factor_state WHERE userId=OLD.userId;
END;
-- plugin api-key
CREATE TRIGGER clear_scope AFTER DELETE ON apikey
BEGIN
 DELETE FROM key_scope WHERE keyId=OLD.id;
END;
-- plugin teams
CREATE TRIGGER count_team_add AFTER INSERT ON teamMember
BEGIN
 UPDATE team SET memberCount=(SELECT count(*) FROM teamMember WHERE teamId=NEW.teamId) -- requires teams
 WHERE id=NEW.teamId; -- requires teams
END;
-- plugin teams
CREATE TRIGGER count_team_remove AFTER DELETE ON teamMember
BEGIN
 UPDATE team SET memberCount=(SELECT count(*) FROM teamMember WHERE teamId=OLD.teamId) -- requires teams
 WHERE id=OLD.teamId; -- requires teams
END;

-- The accepted request and its window move in the same SQLite statement.
-- plugin api-key
CREATE TRIGGER advance_window AFTER UPDATE OF lastRequest ON apikey
WHEN NEW.requestCount=1
BEGIN
 UPDATE key_scope SET windowStart=NEW.lastRequest WHERE keyId=NEW.id;
END;

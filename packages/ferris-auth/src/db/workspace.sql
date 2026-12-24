CREATE TABLE auth_install(version TEXT PRIMARY KEY NOT NULL, organizationId TEXT,
 CHECK(typeof(organizationId) IN ('text','null') AND length(CAST(organizationId AS BLOB))=36
   AND organizationId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(organizationId,'-',''))=32 AND replace(organizationId,'-','') NOT GLOB '*[^0-9a-f]*')
);
INSERT INTO auth_install(version) VALUES('auth-v1');

CREATE VIEW human_member AS
 SELECT m.*, coalesce(m.organizationId=i.organizationId,0) AS home
 FROM member m JOIN organization o ON o.id=m.organizationId
 JOIN user u ON u.id=m.userId CROSS JOIN auth_install i
 WHERE u.role IN ('user','admin','superadmin');

-- Callers bind a single current timestamp against allowedFrom and expiresAt.
CREATE VIEW eligible_session AS
 SELECT s.*, m.home,
 CASE WHEN u.banned=0 THEN 0 ELSE u.banExpires END AS allowedFrom
 FROM session s JOIN human_member m ON m.organizationId=s.activeOrganizationId -- requires organization
 AND m.userId=s.userId JOIN user u ON u.id=s.userId
 WHERE s.impersonatedBy IS NULL -- requires admin
 AND s.activeTeamId IS NULL -- requires teams
 AND (u.twoFactorEnabled=0 OR EXISTS(SELECT 1 FROM factor_session f WHERE f.sessionId=s.id AND f.userId=s.userId)) -- requires two-factor
;

CREATE TRIGGER session_member BEFORE INSERT ON session
 WHEN NOT EXISTS(SELECT 1 FROM human_member
 WHERE userId=NEW.userId AND organizationId=NEW.activeOrganizationId) -- requires organization
BEGIN
 SELECT RAISE(ABORT,'Active membership required');
END;

CREATE TRIGGER virtual_member BEFORE INSERT ON member
 WHEN NEW.role<>'member' AND EXISTS(SELECT 1 FROM user WHERE id=NEW.userId AND role='virtual')
BEGIN
 SELECT RAISE(ABORT,'Interactive member required');
END;
CREATE TRIGGER virtual_manager BEFORE UPDATE OF role,userId ON member
 WHEN NEW.role<>'member' AND EXISTS(SELECT 1 FROM user WHERE id=NEW.userId AND role='virtual')
BEGIN
 SELECT RAISE(ABORT,'Interactive member required');
END;

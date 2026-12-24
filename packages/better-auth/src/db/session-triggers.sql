-- plugin strict
CREATE TRIGGER invalidate_member AFTER DELETE ON member
BEGIN
 DELETE FROM session WHERE userId=OLD.userId AND activeOrganizationId=OLD.organizationId; -- requires organization
 UPDATE apikey SET enabled=0 WHERE id IN (SELECT keyId FROM key_scope WHERE issuerId=OLD.userId AND organizationId=OLD.organizationId); -- requires api-key
END;
-- plugin strict
CREATE TRIGGER invalidate_banned AFTER UPDATE OF banned ON user WHEN NEW.banned=1
BEGIN
 DELETE FROM session WHERE userId=NEW.id;
 UPDATE apikey SET enabled=0 WHERE id IN (SELECT keyId FROM key_scope WHERE issuerId=NEW.id); -- requires api-key
END;

-- plugin strict
CREATE TRIGGER invalidate_demoted AFTER UPDATE OF role,organizationId,userId ON member
 WHEN NEW.role NOT IN ('admin','owner') OR NEW.userId<>OLD.userId OR NEW.organizationId<>OLD.organizationId
BEGIN
 UPDATE apikey SET enabled=0 WHERE id IN (SELECT keyId FROM key_scope WHERE issuerId=OLD.userId AND organizationId=OLD.organizationId); -- requires api-key
 DELETE FROM session WHERE userId=OLD.userId AND activeOrganizationId=OLD.organizationId; -- requires organization
END;
-- plugin strict
CREATE TRIGGER organization_removed AFTER DELETE ON organization
BEGIN
 UPDATE apikey SET enabled=0 WHERE configId='organization' AND referenceId=OLD.id; -- requires api-key
 DELETE FROM session WHERE activeOrganizationId=OLD.id; -- requires organization
 DELETE FROM member WHERE organizationId=OLD.id;
 DELETE FROM invitation WHERE organizationId=OLD.id;
END;

-- Require a verified factor for enrolled users.
-- plugin two-factor
CREATE TRIGGER require_factor BEFORE INSERT ON session
 WHEN EXISTS(SELECT 1 FROM user WHERE id=NEW.userId AND twoFactorEnabled=1)
 AND NOT EXISTS(SELECT 1 FROM factor_session WHERE sessionId=NEW.id AND userId=NEW.userId)
BEGIN
 SELECT RAISE(ABORT,'Second factor required');
END;

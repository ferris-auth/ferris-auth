-- Enforce critical bindings even when the libSQL connection has FKs off.
CREATE TRIGGER scope_binding BEFORE INSERT ON key_scope
 WHEN NOT EXISTS (
  SELECT 1 FROM apikey k JOIN human_member m ON m.userId=NEW.issuerId
  WHERE k.id=NEW.keyId AND m.organizationId=NEW.organizationId
   AND ((k.configId='user' AND k.referenceId=NEW.issuerId)
     OR (k.configId='organization' AND k.referenceId=NEW.organizationId
         AND m.role IN ('owner','admin'))))
BEGIN
 SELECT RAISE(ABORT,'Invalid API key scope');
END;
CREATE TRIGGER immutable_scope BEFORE UPDATE OF keyId,issuerId,organizationId ON key_scope
BEGIN
 SELECT RAISE(ABORT,'Issue a new API key');
END;
CREATE TRIGGER immutable_reference BEFORE UPDATE OF id,configId,referenceId ON apikey
BEGIN
 SELECT RAISE(ABORT,'Issue a new API key');
END;
CREATE TRIGGER account_owner BEFORE INSERT ON account
 WHEN NOT EXISTS(SELECT 1 FROM user WHERE id=NEW.userId AND role<>'virtual')
BEGIN
 SELECT RAISE(ABORT,'Missing interactive user');
END;
CREATE TRIGGER member_parent BEFORE INSERT ON member
 WHEN NOT EXISTS(SELECT 1 FROM user WHERE id=NEW.userId)
 OR NOT EXISTS(SELECT 1 FROM organization WHERE id=NEW.organizationId)
BEGIN
 SELECT RAISE(ABORT,'Missing membership parent');
END;
CREATE TRIGGER check_move BEFORE UPDATE OF userId,organizationId ON member
 WHEN NOT EXISTS(SELECT 1 FROM user WHERE id=NEW.userId)
 OR NOT EXISTS(SELECT 1 FROM organization WHERE id=NEW.organizationId)
BEGIN
 SELECT RAISE(ABORT,'Missing membership parent');
END;
CREATE TRIGGER immutable_session BEFORE UPDATE OF id,userId ON session
BEGIN
 SELECT RAISE(ABORT,'Issue a new session');
END;
CREATE TRIGGER session_scope BEFORE UPDATE OF activeOrganizationId ON session
 WHEN NOT EXISTS(SELECT 1 FROM human_member
 WHERE userId=NEW.userId AND organizationId=NEW.activeOrganizationId)
BEGIN
 SELECT RAISE(ABORT,'Active membership required');
END;

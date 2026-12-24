-- plugin strict
CREATE TRIGGER immutable_kind BEFORE UPDATE OF id,role ON user
 WHEN OLD.id<>NEW.id OR (NEW.role='virtual')<>(OLD.role='virtual')
BEGIN
 SELECT RAISE(ABORT,'Immutable identity kind');
END;
-- plugin strict
CREATE TRIGGER no_replace_user BEFORE INSERT ON user
 WHEN EXISTS(SELECT 1 FROM user WHERE id=NEW.id OR email=NEW.email OR username=NEW.username)
BEGIN
 SELECT RAISE(ABORT,'Identity already exists');
END;
-- plugin strict
CREATE TRIGGER no_replace_login BEFORE UPDATE OF username,email ON user
 WHEN EXISTS(SELECT 1 FROM user WHERE id<>NEW.id AND (email=NEW.email OR username=NEW.username))
BEGIN
 SELECT RAISE(ABORT,'Login already exists');
END;
-- plugin two-factor
CREATE TRIGGER factor_owner BEFORE INSERT ON twoFactor
 WHEN NOT EXISTS(SELECT 1 FROM user WHERE id=NEW.userId AND role<>'virtual')
BEGIN
 SELECT RAISE(ABORT,'Missing interactive user');
END;
-- plugin passkey
CREATE TRIGGER passkey_owner BEFORE INSERT ON passkey
 WHEN NOT EXISTS(SELECT 1 FROM user WHERE id=NEW.userId AND role<>'virtual')
BEGIN
 SELECT RAISE(ABORT,'Missing interactive user');
END;
-- plugin strict
CREATE TRIGGER credential_owner BEFORE UPDATE OF userId ON account
 WHEN NEW.userId<>OLD.userId
BEGIN
 SELECT RAISE(ABORT,'Immutable credential owner');
END;
-- plugin two-factor
CREATE TRIGGER fixed_factor BEFORE UPDATE OF userId ON twoFactor
 WHEN NEW.userId<>OLD.userId
BEGIN
 SELECT RAISE(ABORT,'Immutable factor owner');
END;
-- plugin passkey
CREATE TRIGGER fixed_passkey BEFORE UPDATE OF userId ON passkey
 WHEN NEW.userId<>OLD.userId
BEGIN
 SELECT RAISE(ABORT,'Immutable passkey owner');
END;
-- plugin api-key
CREATE TRIGGER human_key BEFORE INSERT ON apikey
 WHEN NOT ((NEW.configId='user' AND EXISTS(
 SELECT 1 FROM user WHERE id=NEW.referenceId AND role<>'virtual'))
 OR (NEW.configId='organization' AND EXISTS(
 SELECT 1 FROM organization WHERE id=NEW.referenceId)))
BEGIN
 SELECT RAISE(ABORT,'Invalid key reference');
END;

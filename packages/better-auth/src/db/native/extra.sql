-- Native SQLite has no composite team name or case-insensitive login keys.
CREATE TRIGGER team_name_create BEFORE INSERT ON team
 WHEN EXISTS(SELECT 1 FROM team WHERE organizationId=NEW.organizationId
             AND name=NEW.name COLLATE NOCASE)
BEGIN SELECT RAISE(IGNORE); END;
CREATE TRIGGER team_name_change BEFORE UPDATE OF name ON team
 WHEN EXISTS(SELECT 1 FROM team WHERE organizationId=NEW.organizationId
             AND name=NEW.name COLLATE NOCASE AND id<>OLD.id)
BEGIN SELECT RAISE(IGNORE); END;
CREATE TRIGGER protect_inviter BEFORE DELETE ON user
 WHEN EXISTS(SELECT 1 FROM invitation WHERE inviterId=OLD.id)
BEGIN SELECT RAISE(ABORT,'Resolve invitations first'); END;
CREATE TRIGGER user_flags AFTER INSERT ON user
 WHEN NEW.banned IS NULL OR NEW.twoFactorEnabled IS NULL
BEGIN
 UPDATE user SET banned=coalesce(NEW.banned,0),
 twoFactorEnabled=coalesce(NEW.twoFactorEnabled,0) WHERE id=NEW.id;
END;
CREATE TRIGGER fixed_flags BEFORE UPDATE ON user
 WHEN NEW.banned IS NULL OR NEW.twoFactorEnabled IS NULL
BEGIN SELECT RAISE(ABORT,'Missing user flags'); END;

-- A factor is unique per user by policy. The upstream table has no
-- UNIQUE(userId), so the proof table uses user(id) and a factor guard.
CREATE TRIGGER require_seed BEFORE INSERT ON factor_state
 WHEN NOT EXISTS(SELECT 1 FROM twoFactor WHERE userId=NEW.userId)
BEGIN SELECT RAISE(ABORT,'Missing factor'); END;
CREATE TRIGGER fixed_seed_owner BEFORE UPDATE OF userId ON factor_state
 WHEN NEW.userId<>OLD.userId
BEGIN SELECT RAISE(ABORT,'Invalid factor state'); END;
CREATE TRIGGER store_ciphertext AFTER INSERT ON twoFactor
 WHEN typeof(NEW.secret)='blob'
BEGIN UPDATE twoFactor SET secret=hex(NEW.secret) WHERE id=NEW.id; END;
CREATE TRIGGER rotate_ciphertext AFTER UPDATE OF secret ON twoFactor
 WHEN typeof(NEW.secret)='blob'
BEGIN UPDATE twoFactor SET secret=hex(NEW.secret) WHERE id=NEW.id; END;

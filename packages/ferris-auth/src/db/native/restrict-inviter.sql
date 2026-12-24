CREATE TRIGGER protect_inviter BEFORE DELETE ON user
 WHEN EXISTS(SELECT 1 FROM invitation WHERE inviterId=OLD.id)
BEGIN SELECT RAISE(ABORT,'Resolve invitations first'); END;

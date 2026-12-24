CREATE TRIGGER clear_active_team AFTER DELETE ON teamMember
BEGIN
 UPDATE session SET activeTeamId=NULL
 WHERE activeTeamId=OLD.teamId AND userId=OLD.userId;
END;

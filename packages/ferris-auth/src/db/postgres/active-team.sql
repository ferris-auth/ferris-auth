CREATE FUNCTION auth_clear_active_team() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 UPDATE session SET "activeTeamId"=NULL
 WHERE "activeTeamId"=OLD."teamId" AND "userId"=OLD."userId";
 RETURN OLD;
END $$;
-- next
CREATE TRIGGER clear_active_team AFTER DELETE ON "teamMember"
 FOR EACH ROW EXECUTE FUNCTION auth_clear_active_team();

CREATE VIEW eligible_session AS
 SELECT s.*, m.home,
 CASE WHEN NOT u.banned THEN 0::bigint ELSE u."banExpires" END AS "allowedFrom"
 FROM session s JOIN human_member m
 ON m."organizationId"=s."activeOrganizationId" AND m."userId"=s."userId"
 JOIN "user" u ON u.id=s."userId"
 WHERE s."impersonatedBy" IS NULL
 AND s."activeTeamId" IS NULL -- requires teams
 AND (NOT u."twoFactorEnabled" OR EXISTS (SELECT 1 FROM factor_session f -- requires two-factor
      WHERE f."sessionId"=s.id AND f."userId"=s."userId")) -- requires two-factor
;
-- next
CREATE FUNCTION auth_session_scope() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 PERFORM 1 FROM member m JOIN "user" u ON u.id=m."userId"
 WHERE m."userId"=NEW."userId" AND m."organizationId"=NEW."activeOrganizationId"
   AND u.role IN ('user','admin','superadmin') FOR SHARE OF m,u;
 IF NOT FOUND THEN
  RAISE EXCEPTION 'Active membership required' USING ERRCODE='23514';
 END IF;
 RETURN NEW;
END $$;
-- next
CREATE TRIGGER session_scope BEFORE INSERT OR UPDATE OF "activeOrganizationId" ON session
 FOR EACH ROW EXECUTE FUNCTION auth_session_scope();

DROP TRIGGER policy_session_UPDATE;
DROP TRIGGER session_scope;
CREATE TRIGGER session_scope BEFORE UPDATE OF activeOrganizationId ON session
WHEN NOT EXISTS (
 SELECT 1 FROM human_member WHERE userId=NEW.userId
   AND (NEW.activeOrganizationId IS NULL OR organizationId=NEW.activeOrganizationId)
)
BEGIN
 SELECT RAISE(ABORT,'Active membership required');
END;
CREATE TRIGGER unselected_without_scope BEFORE UPDATE ON session
WHEN NEW.activeOrganizationId IS NULL
 AND (NEW.activeTeamId IS NOT NULL OR NEW.impersonatedBy IS NOT NULL)
BEGIN
 SELECT RAISE(ABORT,'Unselected session cannot hold a scope');
END;

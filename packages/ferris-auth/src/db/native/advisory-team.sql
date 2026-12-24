-- Display and standalone defaults only. No scoped view reads this table.
CREATE TABLE session_team_hint(
 sessionId TEXT PRIMARY KEY NOT NULL REFERENCES session(id) ON DELETE CASCADE,
 organizationId TEXT NOT NULL REFERENCES organization(id) ON DELETE CASCADE,
 teamId TEXT NOT NULL REFERENCES team(id) ON DELETE CASCADE
);

CREATE TRIGGER remember_revoked_team BEFORE DELETE ON teamMember
BEGIN
 INSERT OR REPLACE INTO session_team_hint(sessionId,organizationId,teamId)
 SELECT s.id,s.activeOrganizationId,t.id
 FROM session s JOIN team t ON t.id=s.activeTeamId AND t.organizationId=s.activeOrganizationId
 JOIN organization o ON o.id=s.activeOrganizationId
 WHERE s.userId=OLD.userId AND t.id=OLD.teamId;
END;

CREATE TRIGGER forget_team_hint_on_scope_change AFTER UPDATE OF activeOrganizationId ON session
WHEN NEW.activeOrganizationId IS NOT OLD.activeOrganizationId
BEGIN
 DELETE FROM session_team_hint WHERE sessionId=OLD.id;
END;

CREATE TRIGGER forget_team_hint_on_session_delete AFTER DELETE ON session
BEGIN
 DELETE FROM session_team_hint WHERE sessionId=OLD.id;
END;

CREATE TRIGGER forget_team_hint_on_team_delete AFTER DELETE ON team
BEGIN
 DELETE FROM session_team_hint WHERE teamId=OLD.id;
END;

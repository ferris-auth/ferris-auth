use super::*;
use auth_core::storage::org::lifecycle::Change::{self, *};

pub(super) fn build(change: Change<'_>) -> Result<(String, Vec<Value>)> {
    match change {
        Active(s, u, o, t) => bind!(
            "SELECT activeTeamId FROM eligible_session WHERE id=? AND userId=? AND activeOrganizationId=? AND expiresAt>?4 AND allowedFrom<=?4",
            s,
            u,
            o,
            t
        ),
        TeamHint(s, u, o, t) => bind!(
            "SELECT h.teamId FROM session_team_hint h JOIN eligible_session s ON h.sessionId=s.id
             WHERE s.id=?1 AND s.userId=?2 AND s.activeOrganizationId=?3
             AND h.organizationId=?3 AND s.activeTeamId IS NULL AND s.expiresAt>?4 AND s.allowedFrom<=?4",
            s, u, o, t
        ),
        ClearTeamHint(s) => bind!("DELETE FROM session_team_hint WHERE sessionId=?", s),
        Choose(s, u, o, team, t) => bind!(
            "UPDATE session SET activeTeamId=?, updatedAt=? WHERE id=? AND userId=? AND activeOrganizationId=?",
            team,
            t,
            s,
            u,
            o
        ),
        Edit {
            org,
            name,
            slug,
            logo,
            metadata,
        } => bind!(
            "UPDATE organization SET name=?,slug=?,logo=?,metadata=? WHERE id=?",
            name,
            slug,
            logo,
            metadata,
            org
        ),
        Delete(org) => bind!(
            "DELETE FROM organization WHERE id=?1 AND EXISTS
             (SELECT 1 FROM auth_install WHERE organizationId IS NOT NULL AND organizationId<>?1)",
            org
        ),
        AddMember {
            id,
            org,
            user,
            role,
            at,
        } => bind!(
            "INSERT INTO member(id,organizationId,userId,role,createdAt) VALUES(?,?,?,?,?)",
            id,
            org,
            user,
            role,
            at
        ),
        Size(org) => bind!("SELECT count(*) FROM member WHERE organizationId=?", org),
    }
}

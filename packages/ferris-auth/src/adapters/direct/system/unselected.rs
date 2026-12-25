use super::super::{FIELDS, HUMAN};
use super::*;

pub(super) fn query(
    digest: &str,
    now: i64,
    teams: bool,
    factors: bool,
) -> Result<(String, Vec<Value>)> {
    let team = if teams {
        "AND s.activeTeamId IS NULL"
    } else {
        ""
    };
    let factor = if factors {
        "AND (u.twoFactorEnabled=0 OR EXISTS (SELECT 1 FROM factor_session f
         WHERE f.sessionId=s.id AND f.userId=s.userId))"
    } else {
        "AND u.twoFactorEnabled=0"
    };
    bind!(
        format!(
            "SELECT {FIELDS}, s.id AS sessionId, s.expiresAt,
             s.createdAt AS sessionCreated, s.updatedAt AS sessionUpdated,
             s.ipAddress, s.userAgent
             FROM session s JOIN auth_user u ON u.id=s.userId
             WHERE s.token=?1 AND s.expiresAt>?2 AND s.activeOrganizationId IS NULL
             AND s.impersonatedBy IS NULL AND {HUMAN} {team} {factor}"
        ),
        digest,
        now
    )
}

pub(super) fn change(
    session: &str,
    user: &str,
    target: Option<&str>,
    at: i64,
) -> Result<(String, Vec<Value>)> {
    bind!(
        "UPDATE session SET activeOrganizationId=?1,activeTeamId=NULL,updatedAt=?2
         WHERE id=?3 AND userId=?4 AND expiresAt>?2 AND impersonatedBy IS NULL",
        target,
        at,
        session,
        user
    )
}

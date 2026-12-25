use auth_core::storage::system::Op;
use libsql::{Result, Value, params};
mod unselected;

pub(crate) fn build(op: Op<'_>) -> Result<(String, Vec<Value>)> {
    use Op::*;
    match op {
        ReadUnselected { digest, now, teams, factors } => {
            unselected::query(digest, now, teams, factors)
        }
        ChangeSelection { session,user,target,at } => unselected::change(session,user,target,at),
        LastLogin { method, digest, now } => bind!(
            "UPDATE user SET lastLoginMethod=?1 WHERE id IN
             (SELECT userId FROM eligible_session
              WHERE token=?2 AND expiresAt>?3 AND allowedFrom<=?3)",
            method, digest, now
        ),
        ReadMarkers => Ok(("SELECT version FROM auth_schema LIMIT 2".into(), Vec::new())),
        Marker(v) => bind!("SELECT version FROM auth_schema WHERE version=?", v),
        SaveMarker(v) => bind!("INSERT INTO auth_schema(version) VALUES(?)", v),
        Admin {
            id,
            email,
            name,
            now,
        } => bind!(
            "INSERT INTO user (id,name,email,emailVerified,role,createdAt,updatedAt,username,displayUsername)
             SELECT ?1,'System administrator',?2,0,'superadmin',?3,?3,?4,?4
             WHERE NOT EXISTS(SELECT 1 FROM user)
             AND EXISTS(SELECT 1 FROM auth_install WHERE organizationId IS NULL)",
            id,
            email,
            now,
            name
        ),
        Credential {
            id,
            user,
            hash,
            now,
        } => bind!(
            "INSERT INTO account(id,userId,accountId,providerId,password,createdAt,updatedAt)
             VALUES(?1,?2,?2,'credential',?3,?4,?4)",
            id,
            user,
            hash,
            now
        ),
        Organization(org, t) => bind!(
            "INSERT INTO organization(id,name,slug,createdAt) VALUES(?,'Home','home',?)",
            org,
            t
        ),
        Owner { id, user, org, now } => bind!(
            "INSERT INTO member(id,userId,organizationId,role,createdAt) VALUES(?,?,?,'owner',?)",
            id,
            user,
            org,
            now
        ),
        Home(org) => bind!(
            "UPDATE auth_install SET organizationId=? WHERE version='auth-v1' AND organizationId IS NULL",
            org
        ),
        Proof(session, user) => bind!(
            "INSERT INTO factor_session(sessionId,userId) VALUES(?,?)",
            session,
            user
        ),
        Probe(p) => {
            let names = p
                .sources()
                .iter()
                .map(|(t, _)| format!("\"{t}\""))
                .collect::<Vec<_>>();
            let fields = p
                .sources()
                .iter()
                .flat_map(|(t, cols)| cols.iter().map(move |c| format!("\"{t}\".\"{c}\"")))
                .collect::<Vec<_>>();
            Ok((
                format!(
                    "SELECT {} FROM {} LIMIT 0",
                    fields.join(","),
                    names.join(",")
                ),
                vec![],
            ))
        }
    }
}

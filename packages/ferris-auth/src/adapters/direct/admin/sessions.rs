use super::*;
pub(super) fn build(op: Op<'_>) -> Result<(String, Vec<Value>)> {
    match op {
        Op::OwnedSession(user, key, by_id) => {
            let field = if by_id { "id" } else { "token" };
            bind!(
                format!("SELECT id FROM session WHERE userId=? AND {field}=?"),
                user,
                key
            )
        }
        Op::RevokeOwned(user, key, by_id) => {
            let field = if by_id { "id" } else { "token" };
            bind!(
                format!("DELETE FROM session WHERE userId=? AND {field}=?"),
                user,
                key
            )
        }
        Op::RevokeActiveOthers(user, keep, now) => bind!(
            "DELETE FROM session WHERE userId=? AND id<>? AND expiresAt>?",
            user,
            keep,
            now
        ),
        Op::Sessions(id, teams) => {
            let cols = auth_core::storage::admin::SESSION_FIELDS.join(",");
            let team = if teams { ",activeTeamId" } else { "" };
            return Ok((
                format!("SELECT {cols}{team} FROM session WHERE userId=? ORDER BY id"),
                vec![Value::Text(id.into())],
            ));
        }
        Op::RevokeUser(id) | Op::RevokeId(id) => {
            let key = if matches!(op, Op::RevokeUser(_)) {
                "userId"
            } else {
                "id"
            };
            return Ok((
                format!("DELETE FROM session WHERE {key}=?"),
                vec![Value::Text(id.into())],
            ));
        }
        _ => unreachable!("only session operations"),
    }
}

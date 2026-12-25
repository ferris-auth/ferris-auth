use super::*;
use crate::{adapters::Operation, auth::cookie};
use auth_core::storage::admin::Op;

pub(super) async fn perform(
    auth: &Auth,
    tx: &Connection,
    role: &str,
    path: &str,
    data: Value,
) -> Reply {
    let listing = path == "/admin/list-user-sessions";
    if role != "superadmin" {
        return Ok(if listing {
            error(
                S::FORBIDDEN,
                "YOU_ARE_NOT_ALLOWED_TO_LIST_USERS_SESSIONS",
                "You are not allowed to list users sessions",
            )
        } else {
            error(
                S::FORBIDDEN,
                "YOU_ARE_NOT_ALLOWED_TO_REVOKE_USERS_SESSIONS",
                "You are not allowed to revoke users sessions",
            )
        });
    }
    let invalid = || error(S::BAD_REQUEST, "VALIDATION_ERROR", "Invalid request");
    if path == "/admin/revoke-user-session" {
        // Lists expose session IDs only.
        let digest;
        let op = match (data.get("sessionToken"), data.get("sessionId")) {
            (Some(Value::String(token)), None) if !token.is_empty() => {
                digest = cookie::digest(token);
                Operation::Logout(&digest)
            }
            (None, Some(Value::String(id))) if !id.is_empty() => Operation::Admin(Op::RevokeId(id)),
            _ => return Ok(invalid()),
        };
        auth.adapter.execute(tx, op).await.map_err(unavailable)?;
    } else {
        let Some(id) = data["userId"].as_str().filter(|v| !v.is_empty()) else {
            return Ok(invalid());
        };
        if listing {
            let op = Operation::Admin(Op::Sessions(id, auth.plugins.teams()));
            let mut rows = auth.adapter.query(tx, op).await.map_err(unavailable)?;
            let mut list = vec![];
            while let Some(row) = rows.next().await.map_err(unavailable)? {
                list.push(read::session_row(row, auth.plugins.teams()).map_err(unavailable)?);
            }
            return Ok(Json(json!({"sessions":list})).into_response());
        }
        auth.adapter
            .execute(tx, Operation::Admin(Op::RevokeUser(id)))
            .await
            .map_err(unavailable)?;
    }
    Ok(Json(json!({"success":true})).into_response())
}

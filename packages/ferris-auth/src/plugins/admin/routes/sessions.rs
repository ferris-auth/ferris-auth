use super::*;
use crate::{adapters::Operation, auth::cookie};
use auth_core::storage::admin::Op;
use axum::{
    Extension,
    http::{HeaderMap, Uri},
};
type Reply = AuthResult<Response>;

pub(super) async fn handle(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    uri: Uri,
    policy: Option<Extension<AdminReadPolicy>>,
    default_ban: Option<Extension<AdminDefaultBanDuration>>,
    Json(data): Json<Value>,
) -> Reply {
    let db = auth.database.connect().map_err(unavailable)?;
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let policy = policy.as_ref().map(|p| &p.0);
    let duration = default_ban.map(|v| v.0).unwrap_or_default();
    let result = perform(&auth, &tx, &headers, uri.path(), data, policy, duration).await;
    if result.as_ref().is_ok_and(|r| r.status().is_success()) {
        tx.commit().await.map_err(unavailable)?;
    } else {
        tx.rollback().await.map_err(unavailable)?;
    }
    result
}

async fn perform(auth: &Auth, tx: &Connection, headers: &HeaderMap, path: &str, data: Value, policy: Option<&AdminReadPolicy>, duration: AdminDefaultBanDuration) -> Reply {
    let listing = path == "/admin/list-user-sessions";
    let Some(current) = session::lookup_on(tx, headers, auth).await? else {
        return Ok(error(S::UNAUTHORIZED, "UNAUTHORIZED", "Authentication required"));
    };
    if matches!(path, "/admin/remove-user" | "/admin/impersonate-user") {
        return support::begin(auth, tx, headers, current, path, data).await;
    }
    if path == "/admin/has-permission" {
        return Ok(permission::check(auth, &current.user.role, data, policy));
    }
    if path == "/admin/update-user" {
        return profile::update(auth,tx,&current.user,data).await;
    }
    if matches!(path, "/admin/set-role" | "/admin/ban-user" | "/admin/unban-user") {
        return policy::update(auth, tx, &current.user, path, data, duration).await;
    }
    if current.user.role != "superadmin" {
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

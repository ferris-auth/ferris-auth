//! Standalone read-only impersonation. Never make these sessions eligible for writes.
use super::*;
use crate::adapters::Operation::{self, Admin};
use crate::auth::{SessionResponse, cookie, now_millis};
use auth_core::storage::admin::{Op, actions::Action};
use axum::http::{HeaderMap, header};
mod pair;
mod remove;
mod view;
pub(in crate::auth) use pair::present;
type Reply = AuthResult<Response>;
pub(in crate::auth) const BACKUP: &str = "__Host-better-auth.admin_session";

fn action(a: Action<'_>) -> Operation<'_> {
    Admin(Op::Action(a))
}

pub(super) async fn begin(
    auth: &Auth,
    db: &Connection,
    h: &HeaderMap,
    current: SessionResponse,
    path: &str,
    data: Value,
) -> Reply {
    let delete = path == "/admin/remove-user";
    if current.user.role != "superadmin" {
        let (code, msg) = if delete {
            (
                "YOU_ARE_NOT_ALLOWED_TO_DELETE_USERS",
                "You are not allowed to delete users",
            )
        } else {
            (
                "YOU_ARE_NOT_ALLOWED_TO_IMPERSONATE_USERS",
                "You are not allowed to impersonate users",
            )
        };
        return Ok(error(S::FORBIDDEN, code, msg));
    }
    let Some(id) = data["userId"].as_str().filter(|s| !s.is_empty()) else {
        return Ok(error(S::BAD_REQUEST, "VALIDATION_ERROR", "Invalid request"));
    };
    if delete {
        return remove::run(auth, db, &current.user.id, id).await;
    }
    let Some(original) = pair::value(h, cookie::COOKIE).filter(|_| !present(h)) else {
        return Ok(S::UNAUTHORIZED.into_response());
    };
    view::start(auth, db, current, id, original).await
}

pub(in crate::auth) async fn read(auth: &Auth, h: &HeaderMap) -> Reply {
    let c = auth.database.connect().map_err(unavailable)?;
    let tx = c.transaction().await.map_err(unavailable)?;
    let body = match pair::lookup(auth, &tx, h).await? {
        Some((_, _, _, body)) => Json(body).into_response(),
        None => pair::clear(Json(Value::Null)),
    };
    tx.rollback().await.map_err(unavailable)?;
    Ok(body)
}

pub(super) async fn stop(State(auth): State<Arc<Auth>>, h: HeaderMap) -> Reply {
    if !present(&h) {
        if session::session_for_headers(&auth, &h).await?.is_none() {
            return Ok(S::UNAUTHORIZED.into_response());
        }
        return Ok((
            S::BAD_REQUEST,
            Json(json!({"message":"You are not impersonating anyone"})),
        )
            .into_response());
    }
    pair::end(&auth, &h, false).await
}

pub(in crate::auth) async fn logout(auth: &Auth, h: &HeaderMap) -> Reply {
    pair::end(auth, h, true).await
}

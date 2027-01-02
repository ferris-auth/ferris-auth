//! Admin profile. Mount inside the existing origin middleware.
use crate::auth::{Auth, AuthResult, errors::error, session, unavailable};
use crate::storage::Connection;
use axum::{
    Json, Router,
    extract::{Request, State},
    http::StatusCode as S,
    response::{IntoResponse, Response},
    routing::get,
};
use serde_json::{Value, json};
use std::sync::Arc;
mod policy;
pub use policy::{AdminDefaultBanDuration, AdminDefaultBanReason};
pub(in crate::auth) mod support;
mod password;
mod create;
pub use create::AdminDefaultRole;
mod profile;
mod permission;
pub use permission::{AdminBanPolicy, AdminReadAction, AdminReadPolicy};
mod query;
mod sessions;
use axum::routing::post;
pub(in crate::auth) mod read;
#[cfg(test)]
mod tests;

pub(in crate::auth) fn router(registry: &auth_core::Registry) -> Router<Arc<Auth>> {
    if !registry.has("admin") {
        return Router::new();
    }
    Router::new()
        .route("/admin/list-users", get(list))
        .route("/admin/get-user", get(one))
        .route("/admin/has-permission", post(sessions::handle))
        .route("/admin/update-user", post(sessions::handle))
        .route("/admin/set-user-password", post(password::handle))
        .route("/admin/create-user",post(create::handle))
        .route("/admin/remove-user", post(sessions::handle))
        .route("/admin/impersonate-user", post(sessions::handle))
        .route("/admin/stop-impersonating", post(support::stop))
        .route("/admin/set-role", post(sessions::handle))
        .route("/admin/ban-user", post(sessions::handle))
        .route("/admin/unban-user", post(sessions::handle))
        .route("/admin/list-user-sessions", post(sessions::handle))
        .route("/admin/revoke-user-session", post(sessions::handle))
        .route("/admin/revoke-user-sessions", post(sessions::handle))
}
async fn list(State(auth): State<Arc<Auth>>, req: Request) -> AuthResult<Response> {
    handle(auth, req, false).await
}
async fn one(State(auth): State<Arc<Auth>>, req: Request) -> AuthResult<Response> {
    handle(auth, req, true).await
}
async fn handle(auth: Arc<Auth>, req: Request, one: bool) -> AuthResult<Response> {
    let db = auth.database.connect().map_err(unavailable)?;
    let tx = db.transaction().await.map_err(unavailable)?;
    let result = respond(&tx, req, one, &auth).await;
    tx.rollback().await.map_err(unavailable)?;
    result
}
async fn respond(db: &Connection, req: Request, one: bool, auth: &Auth) -> AuthResult<Response> {
    let Some(current) = session::lookup_on(db, req.headers(), auth).await? else {
        return Ok(error(S::UNAUTHORIZED, "UNAUTHORIZED", "Authentication required"));
    };
    let action = if one { AdminReadAction::Get } else { AdminReadAction::List };
    if !permission::allows(auth, &current.user.role, action, req.extensions().get()) {
        return Ok(if one {
            error(
                S::FORBIDDEN,
                "YOU_ARE_NOT_ALLOWED_TO_GET_USER",
                "You are not allowed to get user",
            )
        } else {
            error(
                S::FORBIDDEN,
                "YOU_ARE_NOT_ALLOWED_TO_LIST_USERS",
                "You are not allowed to list users",
            )
        });
    }
    let Some(q) = query::parse(req.uri(), one) else {
        return Ok(error(S::BAD_REQUEST, "VALIDATION_ERROR", "Invalid request"));
    };
    let Some(body) = read::fetch(auth.adapter, db, q, one).await.map_err(unavailable)? else {
        return Ok(error(S::NOT_FOUND, "USER_NOT_FOUND", "User not found"));
    };
    Ok(([("cache-control", "private, no-store")], Json(body)).into_response())
}

use super::*;
mod messages;
use crate::adapters::Adapter;
use axum::{
    Json,
    extract::{Request, State},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};

pub(super) fn routes(p: &auth_core::Registry) -> Router<Arc<Auth>> {
    let mut api = Router::new();
    for path in [
        "/organization/list",
        "/organization/get-organization",
        "/organization/get-full-organization",
        "/organization/list-invitations",
        "/organization/get-active-member",
        "/organization/get-active-member-role",
        "/organization/list-members",
        "/organization/list-team-members",
        "/organization/list-user-teams",
        "/organization/list-teams",
        "/api-key/list",
        "/api-key/get",
    ] {
        if enabled(p, path) {
            api = api.route(path, get(dispatch));
        }
    }
    for path in [
        "/organization/create",
        "/organization/set-active",
        "/organization/leave",
        "/organization/update-member-role",
        "/organization/has-permission",
        "/organization/check-slug",
        "/organization/remove-team",
        "/organization/create-team",
        "/organization/update-team",
        "/organization/add-team-member",
        "/organization/remove-team-member",
        "/organization/remove-member",
        "/api-key/create",
        "/api-key/update",
        "/api-key/delete",
    ] {
        if enabled(p, path) {
            api = api.route(path, post(dispatch));
        }
    }
    api
}
async fn dispatch(State(auth): State<Arc<Auth>>, req: Request) -> AuthResult<Response> {
    let session = session::session_for_headers(&auth, req.headers())
        .await?
        .ok_or_else(identity::denied)?
        .session;
    let path = req.uri().path().to_owned();
    let invalid = || (StatusCode::BAD_REQUEST, "Invalid request");
    let input: Value = if req.method() == axum::http::Method::GET {
        axum::extract::Query::<std::collections::HashMap<String, String>>::try_from_uri(req.uri())
            .map(|q| json!(q.0))
            .map_err(|_| invalid())?
    } else {
        let bytes = axum::body::to_bytes(req.into_body(), 4096)
            .await
            .map_err(|_| invalid())?;
        serde_json::from_slice(&bytes).map_err(|_| invalid())?
    };
    if !input.is_object() {
        return Err(invalid());
    }
    if path.starts_with("/api-key/") && !auth.plugins.key(input["configId"].as_str().unwrap_or(""))
    {
        return Err(invalid());
    }
    let db = auth.database.connect().map_err(unavailable)?;
    Ok(
        match execute(
            auth.adapter,
            &db,
            &session.id,
            &path,
            input,
            auth.plugins.teams(),
        )
        .await
        {
            Ok(value) => Json(value).into_response(),
            Err(e) => (
                StatusCode::from_u16(e.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                Json(json!({"code":e.code,"message":messages::message(e.code)})),
            )
                .into_response(),
        },
    )
}
async fn execute(
    adapter: Adapter,
    db: &Connection,
    session: &str,
    path: &str,
    body: Value,
    teams: bool,
) -> Result<Value, ApiError> {
    if path.starts_with("/api-key/") {
        return auth_api_key::call_with(adapter.key_compiler(), db, session, path, body)
            .await
            .map_err(|e| ApiError {
                code: e.code,
                status: e.status,
            });
    }
    Organization { teams }
        .call_with(adapter, db, session, path, body)
        .await
}
use crate::plugins::organization::{ApiError, Organization};
use crate::storage::Connection;
fn enabled(p: &auth_core::Registry, path: &str) -> bool {
    if path.starts_with("/api-key/") {
        p.has("api-key")
    } else if path.contains("team") {
        p.teams()
    } else {
        p.has("organization")
    }
}

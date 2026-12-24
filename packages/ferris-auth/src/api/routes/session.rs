pub(super) use super::issue::create_session;
use super::{
    Auth, AuthResult, SessionResponse,
    cookie::{session_digest, with_session_cookie},
    now_millis, unavailable,
};
use crate::adapters::Operation;
use axum::{
    Json,
    extract::State,
    http::HeaderMap,
    response::{IntoResponse, Response},
};

use std::sync::Arc;
pub(super) async fn get_session(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
) -> AuthResult<Response> {
    let found = session_for_headers(&auth, &headers).await?;
    if found.is_none() && session_digest(&headers).is_some() {
        return Ok(with_session_cookie(Json(found), "", 0));
    }
    if auth.managed {
        return Ok(Json(found.map(|f| super::managed::body(&f.user, &f.session))).into_response());
    }
    Ok(Json(found).into_response())
}

pub(super) async fn session_for_headers(
    auth: &Auth,
    headers: &HeaderMap,
) -> AuthResult<Option<SessionResponse>> {
    let connection = auth.database.connect().map_err(unavailable)?;
    lookup_on(&connection, headers, auth).await
}

pub(super) async fn lookup_on(
    connection: &crate::storage::Connection,
    headers: &HeaderMap,
    auth: &Auth,
) -> AuthResult<Option<SessionResponse>> {
    let Some(token) = session_digest(headers) else {
        return Ok(None);
    };
    auth.adapter
        .one(
            connection,
            Operation::Lookup(auth.managed, &token, now_millis()),
            super::users::read_session,
        )
        .await
        .map_err(unavailable)
}

pub(super) async fn sign_out(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
) -> AuthResult<Response> {
    if let Some(token) = session_digest(&headers) {
        let connection = auth.database.connect().map_err(unavailable)?;
        auth.adapter
            .execute(&connection, Operation::Logout(&token))
            .await
            .map_err(unavailable)?;
    }
    Ok(with_session_cookie(
        Json(serde_json::json!({"success": true})),
        "",
        0,
    ))
}

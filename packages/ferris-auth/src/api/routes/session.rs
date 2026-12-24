pub(super) use super::issue::create_session;
use super::{
    Auth, AuthResult, SessionResponse,
    cookie::{session_digest, with_session_cookie},
    now_millis, unavailable,
};
use crate::adapters::Operation;
use axum::{
    Json,
    Extension, extract::State,
    http::HeaderMap,
    response::{IntoResponse, Response},
};

use std::sync::Arc;
pub(super) async fn get_session(
    State(auth): State<Arc<Auth>>,
    capability: Option<Extension<super::schema::StandaloneSchema>>,
    headers: HeaderMap,
) -> AuthResult<Response> {
    if auth.managed.is_none() && auth.plugins.has("admin") && super::admin::routes::support::present(&headers) {
        return super::admin::routes::support::read(&auth, &headers).await;
    }
    let found = session_for_headers(&auth, &headers).await?;
    if found.is_none() && session_digest(&headers).is_some() {
        if auth.managed.is_none() && capability.as_ref().is_some_and(|c| c.unselected) {
            let db = auth.database.connect().map_err(unavailable)?;
            let unselected = super::users::unselected::read(auth.adapter, &db, &auth.plugins, &headers)
                .await
                .map_err(unavailable)?;
            if let Some(value) = unselected {
                return Ok(Json(value).into_response());
            }
        }
        return Ok(with_session_cookie(Json(found), "", 0));
    }
    if let Some(policy) = auth.managed {
        return Ok(Json(found.map(|f| super::managed::body(policy.project_session, &f.user, &f.session))).into_response());
    }
    super::users::advisory_team::project(&auth, found, capability.is_some_and(|c| c.advisory_team)).await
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
    let mut found = auth
        .adapter
        .one(
            connection,
            Operation::Lookup(auth.managed.is_some(), &token, now_millis()),
            super::users::read_session,
        )
        .await
        .map_err(unavailable)?;
    if auth.plugins.active_teams()
        && let Some(payload) = &mut found
    {
        use auth_core::storage::org::{Op, lifecycle::Change};
        let s = &mut payload.session;
        let task = Change::Active(&s.id, &s.user_id, &s.active_organization_id, now_millis());
        let op = Operation::Org(Op::Lifecycle(task));
        let row = auth
            .adapter
            .query(connection, op)
            .await
            .map_err(unavailable)?
            .next()
            .await
            .map_err(unavailable)?;
        let Some(row) = row else { return Ok(None) };
        s.active_team_id = row.get(0).map_err(unavailable)?;
    }
    Ok(found)
}

pub(super) async fn sign_out(State(auth): State<Arc<Auth>>, headers: HeaderMap) -> AuthResult<Response> {
    if auth.managed.is_none() && auth.plugins.has("admin") && super::admin::routes::support::present(&headers) {
        return super::admin::routes::support::logout(&auth, &headers).await;
    }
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

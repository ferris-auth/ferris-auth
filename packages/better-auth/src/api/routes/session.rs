pub(super) use super::issue::create_session;
use super::{
    Auth, AuthResult, Session, SessionResponse,
    cookie::{session_digest, with_session_cookie},
    now_millis, read_user, unavailable,
};
use axum::{
    Json,
    extract::State,
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use libsql::params;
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
    lookup_on(&connection, headers, auth.managed).await
}

pub(super) async fn lookup_on(
    connection: &libsql::Connection,
    headers: &HeaderMap,
    managed: bool,
) -> AuthResult<Option<SessionResponse>> {
    let Some(token) = session_digest(headers) else {
        return Ok(None);
    };
    let mut rows = connection
        .query(
            &crate::auth::managed::sql("SELECT s.id, s.userId, s.expiresAt, u.id, u.name, u.email, u.emailVerified, u.role, u.username,u.twoFactorEnabled,coalesce(u.displayUsername,u.username),u.createdAt,u.updatedAt,u.image,u.banned,u.banReason,u.banExpires,s.activeOrganizationId,s.home,s.createdAt,s.updatedAt,s.ipAddress,s.userAgent
         FROM eligible_session s JOIN auth_user u ON u.id=s.userId
         WHERE s.token=?1 AND s.expiresAt>?2 AND s.allowedFrom<=?2",managed),
            params![token, now_millis()],
        )
        .await
        .map_err(unavailable)?;
    let value = rows
        .next()
        .await
        .map_err(unavailable)?
        .map(|row| -> libsql::Result<_> {
            Ok(SessionResponse {
                session: Session {
                    created_at: super::users::timestamp(row.get(19)?),
                    updated_at: super::users::timestamp(row.get(20)?),
                    ip_address: row.get::<Option<String>>(21)?.unwrap_or_default(),
                    user_agent: row.get::<Option<String>>(22)?.unwrap_or_default(),
                    active_team_id: None,
                    id: row.get(0)?,
                    user_id: row.get(1)?,
                    expires_at: row.get(2)?,
                    active_organization_id: row.get(17)?,
                    home: row.get::<i64>(18)? == 1,
                    impersonated_by: None,
                },
                user: read_user(&row, 3)?,
            })
        })
        .transpose()
        .map_err(unavailable)?;
    Ok(value)
}

pub(super) async fn sign_out(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
) -> AuthResult<Response> {
    if let Some(token) = session_digest(&headers) {
        let connection = auth.database.connect().map_err(unavailable)?;
        connection
            .execute("DELETE FROM session WHERE token = ?1", [token])
            .await
            .map_err(unavailable)?;
    }
    Ok(with_session_cookie(
        Json(serde_json::json!({"success": true})),
        "",
        0,
    ))
}

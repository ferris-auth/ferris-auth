use super::{
    AuthResult, Session, User,
    cookie::{digest, random_token, session_digest, with_session_cookie},
    now_millis, unavailable,
};
use axum::{
    Json,
    http::{HeaderMap, header},
    response::Response,
};
use libsql::{Connection, params};
use uuid::Uuid;
const SESSION_SECONDS: i64 = 8 * 60 * 60;
pub(super) async fn create_session(
    connection: &Connection,
    headers: &HeaderMap,
    user: User,
    managed: bool,
) -> AuthResult<Response> {
    let transaction = connection
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let (org, home) = super::workspace::preferred(&transaction, &user.id)
        .await
        .map_err(unavailable)?
        .ok_or_else(super::identity::denied)?;
    let token = random_token();
    let session = Session {
        created_at: String::new(),
        updated_at: String::new(),
        ip_address: String::new(),
        user_agent: String::new(),
        active_team_id: None,
        id: Uuid::now_v7().to_string(),
        user_id: user.id.clone(),
        active_organization_id: org.clone(),
        home,
        impersonated_by: None,
        expires_at: now_millis() + SESSION_SECONDS * 1000,
    };
    let user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .filter(|value| value.len() <= 512);

    transaction
        .execute(
            "DELETE FROM session WHERE expiresAt <= ?1 OR token = ?2",
            params![now_millis(), session_digest(headers)],
        )
        .await
        .map_err(unavailable)?;
    if user.two_factor_enabled {
        transaction
            .execute(
                "INSERT INTO factor_session(sessionId,userId) VALUES(?,?)",
                params![session.id.clone(), user.id.clone()],
            )
            .await
            .map_err(unavailable)?;
    }
    let added = transaction
        .execute(
            &crate::auth::managed::sql("INSERT INTO session (id, userId, token, expiresAt, userAgent, createdAt, updatedAt, activeOrganizationId)
         SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?6, ?8 FROM auth_user
         WHERE id=?2 AND role IN ('user','admin','superadmin') AND twoFactorEnabled=?7 AND (banned=0 OR banExpires<=?6)",managed),
            params![
                session.id.clone(),
                session.user_id.clone(),
                digest(&token),
                session.expires_at,
                user_agent,
                now_millis(),
                user.two_factor_enabled as i64,
                org
            ],
        )
        .await
        .map_err(unavailable)?;
    if added != 1 {
        return Err(super::identity::denied());
    }
    transaction.commit().await.map_err(unavailable)?;
    Ok(with_session_cookie(
        Json(if managed {
            super::managed::body(&user, &session)
        } else {
            serde_json::json!({"redirect":false,"user":user})
        }),
        &token,
        SESSION_SECONDS,
    ))
}

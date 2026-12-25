use super::{
    AuthResult, Session, User,
    cookie::{digest, random_token, session_digest, with_session_cookie},
    now_millis, unavailable,
};
use crate::adapters::Operation;
use crate::storage::Connection;
use axum::{
    Json,
    http::{HeaderMap, header},
    response::Response,
};
use uuid::Uuid;
#[path = "issue/ban.rs"] mod ban;
const SESSION_SECONDS: i64 = 8 * 60 * 60;
pub(super) async fn create_session(
    connection: &Connection,
    headers: &HeaderMap,
    user: User,
    auth: &super::Auth,
    opts: super::sign_in::input::Options,
) -> AuthResult<Response> {
    let transaction = connection
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let result = create_session_on(&transaction, headers, user, auth, opts).await;
    if result.is_ok() {
        transaction.commit().await.map_err(unavailable)?;
    } else {
        transaction.rollback().await.map_err(unavailable)?;
    }
    result
}

/// Call only after factor verification. Commit before sending cookies.
pub(super) async fn create_session_on(
    transaction: &Connection,
    headers: &HeaderMap,
    mut user: User,
    auth: &super::Auth,
    opts: super::sign_in::input::Options,
) -> AuthResult<Response> {
    ban::expire(auth, transaction, &mut user).await?;
    let (org, home) = auth
        .adapter
        .preferred(transaction, &user.id)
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

    auth.adapter
        .execute(
            transaction,
            Operation::Expire(now_millis(), session_digest(headers).as_deref()),
        )
        .await
        .map_err(unavailable)?;
    if user.two_factor_enabled {
        let proof = auth_core::storage::system::Op::Proof(&session.id, &user.id);
        if auth
            .adapter
            .execute(transaction, Operation::System(proof))
            .await
            .map_err(unavailable)?
            != 1
        {
            return Err(unavailable("Proof could not be saved"));
        }
    }
    let token_digest = digest(&token);
    let stmt = Operation::Issue(
        auth.managed.is_some(),
        crate::adapters::NewSession {
            id: &session.id,
            user: &session.user_id,
            digest: &token_digest,
            expires: session.expires_at,
            agent: user_agent,
            now: now_millis(),
            organization: &org,
            mfa: user.two_factor_enabled,
        },
    );
    let added = auth
        .adapter
        .execute(transaction, stmt)
        .await
        .map_err(unavailable)?;
    if added != 1 {
        return Err(super::identity::denied());
    }
    let mut response = with_session_cookie(
        Json(if let Some(policy) = auth.managed {
            super::managed::body(policy.project_session, &user, &session)
        } else {
            let mut out = serde_json::json!({"redirect":opts.callback.is_some(),"user":user});
            if let Some(url) = &opts.callback {
                out["url"] = serde_json::json!(url.to_str().map_err(unavailable)?);
            }
            out
        }),
        &token,
        if opts.transient { -1 } else { SESSION_SECONDS },
    );
    if let Some(url) = opts.callback {
        response.headers_mut().insert(header::LOCATION, url);
    }
    Ok(response)
}

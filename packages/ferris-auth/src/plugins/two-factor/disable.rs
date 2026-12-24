use super::*;
use crate::adapters::NewSession;
use crate::auth::{cookie::with_session_cookie, errors::error};
use auth_core::storage::factors::Challenge;
use axum::response::Response;

pub(super) async fn disable(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    Json(input): Json<Value>,
) -> AuthResult<Response> {
    let password = input["password"].as_str().unwrap_or_default();
    let (tx, s) = match access::checked(&a, &h, password.into()).await {
        Err((Code::BAD_REQUEST, _)) => {
            return Ok(error(
                Code::BAD_REQUEST,
                "INVALID_PASSWORD",
                "Invalid password",
            ));
        }
        other => other?,
    };
    let user = &s.user.id;
    let token = Zeroizing::new(random_token());
    let sid = id();
    let now = now_millis();
    let expires = s.session.expires_at;
    let prefix = format!("2fa-otp-{user}!%");
    let flows = format!("2fa-flow-{user}!%");
    let result = async {
        verify::once(&a, &tx, Op::Disable(now, user)).await?;
        let removed = a
            .adapter
            .execute(&tx, Operation::Factors(Op::Remove(user)))
            .await
            .map_err(unavailable)?;
        if s.user.two_factor_enabled && removed != 1 {
            return Err(denied());
        }
        // Do not make other sessions eligible by dropping their proof requirement.
        for op in [
            Operation::Factors(Op::Otp(Challenge::Clear(&prefix))),
            Operation::Factors(Op::Otp(Challenge::Clear(&flows))),
            Operation::Factors(Op::ClearProofs(user)),
        ] {
            a.adapter.execute(&tx, op).await.map_err(unavailable)?;
        }
        let revoke = Operation::RevokeOthers(user, &sid);
        if a.adapter.execute(&tx, revoke).await.map_err(unavailable)? == 0 {
            return Err(denied());
        }
        let hash = digest(&token);
        let new = NewSession {
            id: &sid,
            user,
            digest: &hash,
            expires,
            now,
            mfa: false,
            organization: &s.session.active_organization_id,
            agent: Some(&s.session.user_agent),
        };
        if expires <= now
            || a.adapter
                .execute(&tx, Operation::Issue(false, new))
                .await
                .map_err(unavailable)?
                != 1
        {
            return Err(denied());
        }
        Ok(())
    }
    .await;
    if let Err(err) = result {
        tx.rollback().await.map_err(unavailable)?;
        return Err(err);
    }
    tx.commit().await.map_err(unavailable)?;
    let mut response = with_session_cookie(Json(json!({"status":true})), &token, -1);
    flow::clear(&h, &mut response);
    Ok(response)
}

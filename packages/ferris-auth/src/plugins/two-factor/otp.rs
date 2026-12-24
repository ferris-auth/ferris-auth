use super::verify::once;
use super::*;
use crate::auth::{errors::error, session::lookup_on};
use auth_core::storage::factors::Challenge::*;
use axum::response::{IntoResponse, Response};
use ring::hmac;
mod redeem;
pub(super) use redeem::verify;

pub(super) fn invalid_session() -> Response {
    error(
        Code::UNAUTHORIZED,
        "INVALID_TWO_FACTOR_COOKIE",
        "Invalid two factor cookie",
    )
}

mod subject;
use subject::eligible;

fn message(key: &str, id: &str, expires: i64, code: &str) -> Zeroizing<String> {
    Zeroizing::new(format!("{key}:{id}:{expires}:{code}"))
}

pub(super) async fn send(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    opts: Option<Extension<TwoFactorOptions>>,
    body: axum::body::Bytes,
) -> axum::response::Result<Response> {
    if !body.is_empty() {
        let input: Value = serde_json::from_slice(&body).map_err(|_| bad())?;
        if !input.is_object() {
            return Err(bad().into());
        }
        input::flag(&input, "trustDevice")?;
    }
    let cfg = opts.map(|o| o.0).unwrap_or_default();
    let Some((mac, deliver)) = &cfg.otp else {
        return Ok(error(
            Code::BAD_REQUEST,
            "OTP_NOT_CONFIGURED",
            "otp isn't configured",
        ));
    };
    let tx = access::begin(&a).await?;
    let Some(s) = eligible(&a, &tx, &h, &cfg).await? else {
        return Ok(invalid_session());
    };
    let key = s.key;
    let id = id();
    let now = now_millis();
    let expires = (now + 180000).min(s.expires);
    let code = Zeroizing::new(random_chars(b"0123456789", 6)?);
    let tag = hmac::sign(mac, message(&key, &id, expires, &code).as_bytes());
    let value = json!((tag.as_ref(), 0)).to_string();
    a.adapter
        .execute(&tx, Operation::Factors(Op::Otp(Prune(&key, now))))
        .await
        .map_err(unavailable)?;
    once(
        &a,
        &tx,
        Op::Otp(Put {
            id: &id,
            key: &key,
            value: "pending",
            expires,
            now,
        }),
    )
    .await?;
    tx.commit().await.map_err(unavailable)?;

    // Delivery can time out or overlap a resend. Only the reserved row
    // can be armed, and only while the same session remains authorized.
    deliver(s.user.id, code).await.map_err(unavailable)?;
    let tx = access::begin(&a).await?;
    if !eligible(&a, &tx, &h, &cfg)
        .await?
        .is_some_and(|s| s.key == key)
    {
        return Ok(invalid_session());
    }
    once(&a, &tx, Op::Otp(Sent(&id, &key, &value, now_millis()))).await?;
    tx.commit().await.map_err(unavailable)?;
    Ok(Json(json!({"status":true})).into_response())
}

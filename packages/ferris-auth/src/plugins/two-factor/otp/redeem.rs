use super::*;

fn expired() -> Response {
    error(Code::BAD_REQUEST, "OTP_HAS_EXPIRED", "OTP has expired")
}

pub(in crate::auth::identity::factors) async fn verify(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    opts: Option<Extension<TwoFactorOptions>>,
    Json(body): Json<Value>,
) -> AuthResult<Response> {
    if body.get("trustDevice").is_some_and(|v| !v.is_boolean()) {
        return Err(bad());
    }
    let code = body["code"].as_str().ok_or_else(bad)?;
    let tx = access::begin(&a).await?;
    let Some(s) = eligible(&a, &tx, &h).await? else {
        return Ok(invalid_session());
    };
    let Some((mac, _)) = opts.and_then(|o| o.0.otp) else {
        return Ok(expired());
    };
    let key = identifier(&s);
    let op = Operation::Factors(Op::Otp(Take(&key)));
    let row = a
        .adapter
        .one(&tx, op, |r| {
            Ok((r.text("id")?, r.text("value")?, r.ms("expiresAt")?))
        })
        .await
        .map_err(unavailable)?;
    let Some((id, value, expires)) = row else {
        return Ok(expired());
    };
    let (tag, attempts): (Vec<u8>, u8) = serde_json::from_str(&value).map_err(unavailable)?;
    let now = now_millis();
    let response = if expires <= now {
        expired()
    } else if attempts >= 5 {
        error(
            Code::BAD_REQUEST,
            "TOO_MANY_ATTEMPTS_REQUEST_NEW_CODE",
            "Too many attempts. Please request a new code.",
        )
    } else if code.len() == 6
        && hmac::verify(&mac, message(&key, &id, expires, code).as_bytes(), &tag).is_ok()
    {
        // As with verify-totp, keep the session bearer in its HttpOnly cookie.
        Json(json!({"user":s.user})).into_response()
    } else {
        let value = json!((tag, attempts + 1)).to_string();
        once(
            &a,
            &tx,
            Op::Otp(Put {
                id: &id,
                key: &key,
                value: &value,
                expires,
                now,
            }),
        )
        .await?;
        error(Code::UNAUTHORIZED, "INVALID_CODE", "Invalid code")
    };
    tx.commit().await.map_err(unavailable)?;
    Ok(response)
}

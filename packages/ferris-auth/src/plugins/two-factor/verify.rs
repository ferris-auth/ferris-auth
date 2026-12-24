use super::*;

pub(super) async fn consume(
    auth: &Auth,
    db: &Connection,
    user: &str,
    code: &str,
    session: Option<&str>,
    headers: Option<&HeaderMap>,
) -> AuthResult<()> {
    let now = now_millis();
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let result = async {
        if let Some(h) = headers {
            let fresh = crate::auth::session::lookup_on(&tx, h, auth)
                .await?
                .ok_or_else(denied)?;
            if fresh.user.id != user
                || session.is_none() != fresh.user.two_factor_enabled
                || session.is_some_and(|sid| sid != fresh.session.id)
            {
                return Err(denied());
            }
        }
        let (secret, saved, last) = load::load(auth, &tx, user, now, session).await?;
        let otp = totp_rs::Builder::new()
            .with_secret(secret.to_vec())
            .with_skew(1)
            .build()
            .map_err(unavailable)?;
        let step = otp
            .check(code, now as u64 / 1000)
            .map(|v| v as i64)
            .filter(|v| *v > last);
        let mut hashes: Vec<String> = serde_json::from_str(&saved).map_err(unavailable)?;
        let backup = hashes
            .iter()
            .position(|h| h == &digest(code))
            .filter(|_| session.is_none());
        if let Some(index) = backup {
            hashes.remove(index);
        } else if step.is_none() {
            once(auth, &tx, Op::Failure(now + 300000, user)).await?;
            return Ok(false);
        }
        once(auth, &tx, Op::Advance(step.unwrap_or(last), user)).await?;
        once(auth, &tx, Op::Verify(&json!(hashes).to_string(), user)).await?;
        if let Some(keep) = session {
            once(auth, &tx, Op::Session(keep, user)).await?;
            once(auth, &tx, Op::Enable(now, user)).await?;
            auth.adapter
                .execute(&tx, Operation::RevokeOthers(user, keep))
                .await
                .map_err(unavailable)?;
        }
        Ok(true)
    }
    .await;
    match result {
        Err(e) => {
            tx.rollback().await.map_err(unavailable)?;
            Err(e)
        }
        Ok(ok) => {
            tx.commit().await.map_err(unavailable)?;
            if ok { Ok(()) } else { Err(denied()) }
        }
    }
}

async fn once(auth: &Auth, tx: &Connection, op: Op<'_>) -> AuthResult<()> {
    if auth
        .adapter
        .execute(tx, Operation::Factors(op))
        .await
        .map_err(unavailable)?
        != 1
    {
        return Err(denied());
    }
    Ok(())
}

use super::*;

#[must_use]
pub(super) enum Verdict {
    Accepted,
    Invalid,
    MissingSetup,
}

impl Verdict {
    pub fn accepted(self) -> bool {
        matches!(self, Self::Accepted)
    }
}

pub(super) async fn consume(
    auth: &Auth,
    db: &Connection,
    user: &str,
    code: &str,
    session: Option<&str>,
    headers: Option<&HeaderMap>,
) -> AuthResult<Verdict> {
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
        check_on(auth, &tx, user, code, session).await
    }
    .await;
    match result {
        Err(e) => {
            tx.rollback().await.map_err(unavailable)?;
            Err(e)
        }
        Ok(ok) => {
            tx.commit().await.map_err(unavailable)?;
            Ok(ok)
        }
    }
}

pub(super) async fn once(auth: &Auth, tx: &Connection, op: Op<'_>) -> AuthResult<()> {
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

pub(super) async fn check_on(
    auth: &Auth,
    tx: &Connection,
    user: &str,
    code: &str,
    session: Option<&str>,
) -> AuthResult<Verdict> {
    let now = now_millis();
    let (secret, saved, last) = match load::load(auth, tx, user, now, session).await {
        Err((Code::UNAUTHORIZED, _)) if session.is_some() => return Ok(Verdict::MissingSetup),
        other => other?,
    };
    let otp = totp_rs::Builder::new()
        .with_secret(secret.to_vec())
        .with_skew(1)
        .build()
        .map_err(unavailable)?;
    let step = otp
        .check(code, now as u64 / 1000)
        .map(|v| v as i64)
        .filter(|v| *v > last);
    let backup = if session.is_none() && matches!(code.len(), 11 | 43) {
        recovery::consume(auth, user, &saved, code)?
    } else {
        None
    };
    if step.is_none() && backup.is_none() {
        once(auth, tx, Op::Failure(now + 300000, user)).await?;
        return Ok(Verdict::Invalid);
    }
    once(auth, tx, Op::Advance(step.unwrap_or(last), user)).await?;
    once(
        auth,
        tx,
        Op::Verify(backup.as_deref().unwrap_or(&saved), user),
    )
    .await?;
    if let Some(keep) = session {
        once(auth, tx, Op::Session(keep, user)).await?;
        once(auth, tx, Op::Enable(now, user)).await?;
        auth.adapter
            .execute(tx, Operation::RevokeOthers(user, keep))
            .await
            .map_err(unavailable)?;
    }
    Ok(Verdict::Accepted)
}

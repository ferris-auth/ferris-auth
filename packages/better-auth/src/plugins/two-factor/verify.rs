use super::*;

pub(super) async fn consume(
    auth: &Auth,
    db: &Connection,
    user: &str,
    code: &str,
    session: Option<&str>,
) -> AuthResult<()> {
    let keys = auth.identity.advanced()?.keys.as_ref().ok_or_else(denied)?;
    let now = now_millis();
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let row = tx
        .query(
            "SELECT secret,backupCodes,lastStep FROM twoFactor JOIN factor_state USING(userId) WHERE userId=?1
        AND (lockedUntil IS NULL OR lockedUntil<=?2)
        AND ((verified=1 AND ?3 IS NULL) OR (verified=0 AND pendingSession=?3 AND pendingUntil>?2
        AND EXISTS(SELECT 1 FROM eligible_session WHERE allowedFrom<=?2 AND id=?3 AND userId=?1 AND expiresAt>?2)))",
            params![user, now, session],
        )
        .await
        .map_err(unavailable)?
        .next()
        .await
        .map_err(unavailable)?
        .ok_or_else(denied)?;
    let blob: Vec<u8> = row.get(0).map_err(unavailable)?;
    let saved: String = row.get(1).map_err(unavailable)?;
    let last: i64 = row.get(2).map_err(unavailable)?;
    drop(row);
    let secret = keys.open(Store::Totp, user, &blob).map_err(unavailable)?;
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
        tx.execute(
            "UPDATE twoFactor SET failedVerificationCount=(failedVerificationCount+1)%5,
          lockedUntil=CASE WHEN failedVerificationCount>=4 THEN ? ELSE NULL END WHERE userId=?",
            params![now + 300000, user],
        )
        .await
        .map_err(unavailable)?;
        tx.commit().await.map_err(unavailable)?;
        return Err(denied());
    }
    tx.execute(
        "UPDATE factor_state SET lastStep=?,pendingSession=NULL,pendingUntil=NULL WHERE userId=?",
        params![step.unwrap_or(last), user],
    )
    .await
    .map_err(unavailable)?;
    tx.execute(
        "UPDATE twoFactor SET backupCodes=?,failedVerificationCount=0,
        lockedUntil=NULL,verified=1 WHERE userId=?",
        params![json!(hashes).to_string(), user],
    )
    .await
    .map_err(unavailable)?;
    if let Some(keep) = session {
        tx.execute(
            "INSERT INTO factor_session(sessionId,userId) VALUES(?,?)",
            params![keep, user],
        )
        .await
        .map_err(unavailable)?;
        tx.execute(
            "UPDATE user SET twoFactorEnabled=1,updatedAt=? WHERE id=?",
            params![now, user],
        )
        .await
        .map_err(unavailable)?;
        use crate::adapters::Operation;
        auth.adapter
            .execute(&tx, Operation::RevokeOthers(user, keep))
            .await
            .map_err(unavailable)?;
    }
    tx.commit().await.map_err(unavailable)
}

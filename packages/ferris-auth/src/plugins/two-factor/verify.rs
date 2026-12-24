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
    let row = auth
        .adapter
        .query(&tx, Operation::Factors(Op::Load(user, now, session)))
        .await
        .map_err(unavailable)?
        .next()
        .await
        .map_err(unavailable)?
        .ok_or_else(denied)?;
    let blob = match row.get_value(0).map_err(unavailable)? {
        libsql::Value::Blob(v) => v,
        libsql::Value::Text(value) => {
            crate::native_sqlite::ciphertext(&value).ok_or_else(denied)?
        }
        _ => return Err(denied()),
    };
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
        auth.adapter
            .execute(&tx, Operation::Factors(Op::Failure(now + 300000, user)))
            .await
            .map_err(unavailable)?;
        tx.commit().await.map_err(unavailable)?;
        return Err(denied());
    }
    auth.adapter
        .execute(
            &tx,
            Operation::Factors(Op::Advance(step.unwrap_or(last), user)),
        )
        .await
        .map_err(unavailable)?;
    auth.adapter
        .execute(
            &tx,
            Operation::Factors(Op::Verify(&json!(hashes).to_string(), user)),
        )
        .await
        .map_err(unavailable)?;
    if let Some(keep) = session {
        auth.adapter
            .execute(&tx, Operation::Factors(Op::Session(keep, user)))
            .await
            .map_err(unavailable)?;
        auth.adapter
            .execute(&tx, Operation::Factors(Op::Enable(now, user)))
            .await
            .map_err(unavailable)?;

        auth.adapter
            .execute(&tx, Operation::RevokeOthers(user, keep))
            .await
            .map_err(unavailable)?;
    }
    tx.commit().await.map_err(unavailable)
}

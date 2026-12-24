use super::*;
/// Internal verifier. The application supplies scope and required action.
pub async fn verify_key(
    db: &impl Source,
    raw: &str,
    config: &str,
    org: &str,
    resource: &str,
    action: &str,
) -> Result<Value> {
    verify_key_with(direct::build, db, raw, config, org, resource, action).await
}
pub async fn verify_key_with(
    compile: impl Compiler,
    db: &impl Source,
    raw: &str,
    config: &str,
    org: &str,
    resource: &str,
    action: &str,
) -> Result<Value> {
    let tx = db
        .auth_connection()
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    let result = consume(Store(&tx, compile), raw, config, org, resource, action).await;
    if result.is_ok() {
        tx.commit().await?
    } else {
        tx.rollback().await?
    }
    result
}
async fn consume(
    db: Store<'_, impl Compiler>,
    raw: &str,
    config: &str,
    org: &str,
    resource: &str,
    action: &str,
) -> Result<Value> {
    let invalid = err(401, "INVALID_API_KEY");
    if raw.len() != 64 {
        return Err(invalid);
    }
    let t = now();
    let row = db
        .query(Op::Check(&hash(raw), config, org))
        .await?
        .next()
        .await?
        .ok_or(invalid)?;
    if row.get::<i64>(2)? != 1 {
        return Err(err(401, "KEY_DISABLED"));
    }
    if row.get::<i64>(3)? <= t {
        return Err(err(401, "KEY_EXPIRED"));
    }
    let permissions: Value =
        serde_json::from_str(&row.get::<String>(4)?).map_err(|_| err(401, "KEY_NOT_FOUND"))?;
    if (resource, action) != ("workspace", "read") || permissions != json!({"workspace":["read"]}) {
        return Err(err(401, "KEY_NOT_FOUND"));
    }
    let id = row.get::<String>(0)?;
    let quota = row.get::<Option<i64>>(7)?;
    if quota.is_some_and(|remaining| remaining <= 0) {
        return Err(err(429, "USAGE_EXCEEDED"));
    }
    let prior = row.get::<i64>(5)?;
    let count = match row.get::<Option<i64>>(6)? {
        Some(start) if start > t - 86400000 => prior,
        _ => 0,
    };
    if !(0..10).contains(&count) {
        return Err(err(429, "RATE_LIMIT_EXCEEDED"));
    }
    // One guarded write inside the immediate transaction. NULL stays unlimited.
    let changed = db
        .execute(Op::Debit {
            next: count + 1,
            now: t,
            id: &id,
            prior,
            remaining: quota,
        })
        .await?;
    if changed != 1 {
        return Err(err(401, "INVALID_API_KEY"));
    }
    Ok(json!({"valid":true,"error":null,"key":output::load(db,&id).await?}))
}

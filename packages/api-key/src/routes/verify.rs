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
    KeyPolicy::default()
        .verify(compile, db, raw, config, org, resource, action)
        .await
}
pub(crate) async fn consume(
    db: Store<'_, impl Compiler>,
    raw: &str,
    config: &str,
    org: &str,
    resource: &str,
    action: &str,
    policy: KeyPolicy,
    retry_ms: &mut Option<i64>,
) -> Result<Value> {
    let invalid = || err(401, "INVALID_API_KEY");
    if raw.len() != 64 {
        return Err(invalid());
    }
    let t = now();
    let digest = hash(raw);
    let row = db
        .query(Op::Check(&digest, config, org))
        .await?
        .next()
        .await?
        .ok_or_else(invalid)?;
    if row.get::<i64>(2)? != 1 {
        return Err(err(401, "KEY_DISABLED"));
    }
    if row.get::<i64>(3)? <= t {
        let id = row.get::<String>(0)?;
        if db.execute(Op::PurgeExpired(&id, &digest, config, org, t)).await? != 1 {
            return Err(invalid());
        }
        return Err(err(401, "KEY_EXPIRED"));
    }
    let permissions: Value =
        serde_json::from_str(&row.get::<String>(4)?).map_err(|_| err(401, "KEY_NOT_FOUND"))?;
    if (resource, action) != ("workspace", "read") || permissions != json!({"workspace":["read"]}) {
        return Err(err(401, "KEY_NOT_FOUND"));
    }
    let id = row.get::<String>(0)?;
    let mut quota = row.get::<Option<i64>>(7)?;
    let interval = row.get::<Option<i64>>(8)?;
    let amount = row.get::<Option<i64>>(9)?;
    let last = row.get::<Option<i64>>(10)?;
    if interval.is_some() || amount.is_some() || last.is_some() {
        let (Some(interval), Some(amount), Some(remaining)) = (interval, amount, quota) else {
            return Err(err(401, "INVALID_API_KEY"));
        };
        let created = row.get::<i64>(11)?;
        let start = last.unwrap_or(created);
        if !policy.refill
            || interval <= 0
            || amount <= 0
            || remaining < 0
            || start < created
            || start > t
            || created < 0
        {
            return Err(err(401, "INVALID_API_KEY"));
        }
        if t - start > interval {
            if db
                .execute(Op::Refill {
                    id: &id,
                    amount,
                    interval,
                    last,
                    remaining,
                    now: t,
                })
                .await?
                != 1
            {
                return Err(err(429, "USAGE_EXCEEDED"));
            }
            quota = Some(amount);
        }
    }
    if quota.is_some_and(|remaining| remaining <= 0) {
        return Err(err(429, "USAGE_EXCEEDED"));
    }
    let prior = row.get::<i64>(5)?;
    const WINDOW_MS: i64 = 86_400_000;
    let start = row.get::<Option<i64>>(6)?.filter(|s| *s > t - WINDOW_MS);
    let count = if start.is_some() { prior } else { 0 };
    if !(0..10).contains(&count) {
        *retry_ms = start.map(|s| WINDOW_MS - t.saturating_sub(s).max(0));
        return Err(err(429, "RATE_LIMIT_EXCEEDED"));
    }
    // The transaction also rolls back any refill on failure.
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
    let mut key = output::load(db, &id).await?;
    policy.project(db, &mut key).await?;
    Ok(json!({"valid":true,"error":null,"key":key}))
}

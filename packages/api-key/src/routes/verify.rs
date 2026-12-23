use super::*;
/// Internal verifier. The application supplies scope and required action.
pub async fn verify_key(
    db: &Connection,
    raw: &str,
    config: &str,
    org: &str,
    resource: &str,
    action: &str,
) -> Result<Value> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    let result = consume(&tx, raw, config, org, resource, action).await;
    if result.is_ok() {
        tx.commit().await?
    } else {
        tx.rollback().await?
    }
    result
}
async fn consume(
    db: &Connection,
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
        .query(
            "SELECT k.id,k.referenceId,k.enabled,k.expiresAt,k.permissions,k.requestCount,
        s.windowStart,k.remaining FROM apikey k JOIN key_scope s ON s.keyId=k.id
        JOIN user u ON u.id=s.issuerId JOIN member m ON m.userId=u.id
        AND m.organizationId=s.organizationId JOIN organization o ON o.id=m.organizationId
        WHERE k.key=? AND k.configId=? AND s.organizationId=? AND u.banned=0
        AND u.role IN ('user','admin','superadmin') AND k.refillInterval IS NULL
        AND k.refillAmount IS NULL AND k.lastRefillAt IS NULL
        AND (k.remaining IS NULL OR typeof(k.remaining)='integer')
        AND k.rateLimitEnabled=1 AND k.rateLimitMax=10 AND k.rateLimitTimeWindow=86400000
        AND ((k.configId='user' AND k.referenceId=u.id)
        OR (k.configId='organization' AND k.referenceId=o.id AND m.role='owner'))",
            params![hash(raw), config, org],
        )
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
        .execute(
            "UPDATE apikey SET remaining=remaining-1,requestCount=?,lastRequest=?,updatedAt=?
         WHERE id=? AND requestCount=? AND remaining IS ? AND enabled=1 AND expiresAt>?
         AND (remaining IS NULL OR remaining>0)",
            params![count + 1, t, t, id.as_str(), prior, quota, t],
        )
        .await?;
    if changed != 1 {
        return Err(err(401, "INVALID_API_KEY"));
    }
    Ok(json!({"valid":true,"error":null,"key":output::load(db,&id).await?}))
}

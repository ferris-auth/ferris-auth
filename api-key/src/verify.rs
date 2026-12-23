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
        s.windowStart FROM apikey k JOIN key_scope s ON s.keyId=k.id
        JOIN user u ON u.id=s.issuerId JOIN member m ON m.userId=u.id
        AND m.organizationId=s.organizationId JOIN organization o ON o.id=m.organizationId
        WHERE k.key=? AND k.configId=? AND s.organizationId=? AND u.banned=0
        AND u.role IN ('user','admin','superadmin') AND k.remaining IS NULL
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
    let count = match row.get::<Option<i64>>(6)? {
        Some(start) if start > t - 86400000 => row.get::<i64>(5)?,
        _ => 0,
    };
    if !(0..10).contains(&count) {
        return Err(err(429, "RATE_LIMIT_EXCEEDED"));
    }
    db.execute(
        "UPDATE apikey SET requestCount=?,lastRequest=?,updatedAt=? WHERE id=?",
        params![count + 1, t, t, id.as_str()],
    )
    .await?;
    Ok(
        json!({"valid":true,"key":{"id":id,"configId":config,"referenceId":row.get::<String>(1)?,
        "permissions":permissions,"requestCount":count+1}}),
    )
}

use super::*;
pub(super) fn date(t: i64) -> Result<String> {
    chrono::DateTime::from_timestamp_millis(t)
        .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .ok_or(err(500, "INVALID_DATE"))
}
// Explicit allowlist. Neither key nor opaque storage metadata can escape.
pub(super) async fn load(db: &Connection, id: &str) -> Result<Value> {
    let r = db
        .query(
            "SELECT id,name,start,configId,referenceId,enabled,expiresAt,
        createdAt,updatedAt,requestCount,lastRequest,permissions,rateLimitEnabled,
        rateLimitTimeWindow,rateLimitMax,remaining FROM apikey WHERE id=?",
            [id],
        )
        .await?
        .next()
        .await?
        .ok_or(err(404, "KEY_NOT_FOUND"))?;
    let permissions: Value =
        serde_json::from_str(&r.get::<String>(11)?).map_err(|_| err(500, "INVALID_PERMISSIONS"))?;
    Ok(json!({
        "id":r.get::<String>(0)?,"name":r.get::<Option<String>>(1)?,
        "start":r.get::<Option<String>>(2)?,"configId":r.get::<String>(3)?,
        "referenceId":r.get::<String>(4)?,"enabled":r.get::<i64>(5)?==1,
        "expiresAt":r.get::<Option<i64>>(6)?.map(date).transpose()?,
        "createdAt":date(r.get(7)?)?,"updatedAt":date(r.get(8)?)?,
        "requestCount":r.get::<i64>(9)?,"lastRequest":r.get::<Option<i64>>(10)?.map(date).transpose()?,
        "permissions":permissions,"rateLimitEnabled":r.get::<i64>(12)?==1,
        "rateLimitTimeWindow":r.get::<Option<i64>>(13)?,"rateLimitMax":r.get::<Option<i64>>(14)?,
        "metadata":null,"prefix":null,"remaining":r.get::<Option<i64>>(15)?,"refillInterval":null,
        "refillAmount":null,"lastRefillAt":null
    }))
}

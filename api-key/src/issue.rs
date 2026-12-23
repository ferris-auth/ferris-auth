use super::*;
pub(super) async fn create(
    db: &Connection,
    a: &Actor,
    b: &Value,
    c: &str,
    r: &str,
) -> Result<Value> {
    if b.get("expiresIn").is_some() {
        return Err(err(400, "KEY_DISABLED_EXPIRATION"));
    }
    if b.as_object()
        .unwrap()
        .keys()
        .any(|k| !matches!(k.as_str(), "configId" | "organizationId" | "name"))
    {
        return Err(err(400, "SERVER_ONLY_PROPERTY"));
    }
    let name = b["name"]
        .as_str()
        .filter(|n| !n.is_empty())
        .ok_or(err(400, "NAME_REQUIRED"))?;
    if name.encode_utf16().count() > 32 {
        return Err(err(400, "INVALID_NAME_LENGTH"));
    }
    let mut bytes = [0; 48];
    getrandom::fill(&mut bytes).map_err(|_| err(500, "RANDOM_UNAVAILABLE"))?;
    let raw = URL_SAFE_NO_PAD.encode(bytes);
    let start = &raw[..6];
    let permissions = json!({"workspace":["read"]});
    let (k, t) = (id(), now());
    let expiry = t + 2_592_000_000;
    db.execute("INSERT INTO apikey(id,configId,name,start,referenceId,key,enabled,expiresAt,
        createdAt,updatedAt,permissions,rateLimitEnabled,rateLimitMax,rateLimitTimeWindow,requestCount)
        VALUES(?,?,?,?,?,?,1,?,?,?,?,1,10,86400000,0)",
        params![k.as_str(),c,name,start,r,hash(&raw),expiry,t,t,permissions.to_string()]).await?;
    db.execute(
        "INSERT INTO key_scope(keyId,organizationId,issuerId) VALUES(?,?,?)",
        params![k.as_str(), a.org.as_str(), a.user.as_str()],
    )
    .await?;
    Ok(
        json!({"id":k,"key":raw,"name":name,"configId":c,"referenceId":r,"start":start,
        "enabled":true,"permissions":permissions,"expiresAt":expiry,"createdAt":t,"updatedAt":t,
        "rateLimitEnabled":true,"rateLimitMax":10,"rateLimitTimeWindow":86400000,"requestCount":0}),
    )
}

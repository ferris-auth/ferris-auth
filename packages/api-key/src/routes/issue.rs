use super::*;
pub(super) async fn create(
    db: Store<'_, impl Compiler>,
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
    db.execute(Op::Create(NewKey {
        id: &k,
        config: c,
        name,
        start,
        reference: r,
        digest: &hash(&raw),
        expires: expiry,
        now: t,
        permissions: &permissions.to_string(),
    }))
    .await?;
    db.execute(Op::Scope(&k, &a.org, &a.user)).await?;
    let mut out = output::load(db, &k).await?;
    out["key"] = Value::String(raw);
    Ok(out)
}

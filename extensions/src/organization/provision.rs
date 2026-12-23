use super::*;
/// Trusted bootstrap only. Never mount as a client endpoint.
pub async fn provision(
    db: &Connection,
    owner_id: &str,
    name: &str,
    slug: &str,
    enabled: bool,
) -> Result<Value> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    let result = create(&tx, owner_id, name, slug, enabled).await;
    if result.is_ok() {
        tx.commit().await?
    } else {
        tx.rollback().await?
    }
    result
}

async fn create(
    db: &Connection,
    user: &str,
    name: &str,
    slug: &str,
    enabled: bool,
) -> Result<Value> {
    if name.trim().is_empty()
        || name.len() > 128
        || slug.is_empty()
        || slug.len() > 128
        || !slug
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    {
        return Err(err(400, "INVALID_INPUT"));
    }
    db.query(
        "SELECT id FROM user WHERE id=? AND role IN ('user','admin','superadmin')
        AND coalesce(banned,0)=0",
        [user],
    )
    .await?
    .next()
    .await?
    .ok_or(err(403, "FORBIDDEN"))?;
    if db
        .query("SELECT id FROM organization WHERE slug=?", [slug])
        .await?
        .next()
        .await?
        .is_some()
    {
        return Err(err(400, "ORGANIZATION_ALREADY_EXISTS"));
    }
    let (o, m, t) = (id(), id(), now());
    db.execute(
        "INSERT INTO organization(id,name,slug,createdAt) VALUES(?,?,?,?)",
        params![o.as_str(), name, slug, t],
    )
    .await?;
    db.execute(
        "INSERT INTO member(id,organizationId,userId,role,createdAt)
        VALUES(?,?,?,'owner',?)",
        params![m.as_str(), o.as_str(), user, t],
    )
    .await?;
    if enabled {
        let team = teams::create(db, &o, name).await?;
        teams::add(db, team["id"].as_str().unwrap(), user).await?;
    }
    Ok(json!({"id":o,"name":name,"slug":slug,"createdAt":date(t)?,
        "members":[{"id":m,"userId":user,"organizationId":o,"role":"owner","createdAt":date(t)?}]}))
}

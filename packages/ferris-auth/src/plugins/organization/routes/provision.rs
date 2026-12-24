use super::*;
/// Trusted bootstrap only. Never mount as a client endpoint.
pub async fn provision(
    adapter: Adapter,
    db: &Connection,
    owner_id: &str,
    name: &str,
    slug: &str,
    enabled: bool,
) -> Result<Value> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    let result = create(adapter, &tx, owner_id, name, slug, enabled).await;
    if result.is_ok() {
        tx.commit().await?
    } else {
        tx.rollback().await?
    }
    result
}

async fn create(
    adapter: Adapter,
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
    adapter
        .query(db, Operation::Org(Op::Owner(user)))
        .await?
        .next()
        .await?
        .ok_or(err(403, "FORBIDDEN"))?;
    if adapter
        .query(db, Operation::Org(Op::Slug(slug)))
        .await?
        .next()
        .await?
        .is_some()
    {
        return Err(err(400, "ORGANIZATION_ALREADY_EXISTS"));
    }
    let (o, m, t) = (id(), id(), now());
    adapter
        .execute(db, Operation::Org(Op::Create(&o, name, slug, t)))
        .await?;
    adapter
        .execute(db, Operation::Org(Op::AddOwner(&m, &o, user, t)))
        .await?;
    if enabled {
        let team = teams::create(adapter, db, &o, name).await?;
        teams::add(adapter, db, team["id"].as_str().unwrap(), user).await?;
    }
    Ok(json!({"id":o,"name":name,"slug":slug,"createdAt":date(t)?,
        "members":[{"id":m,"userId":user,"organizationId":o,"role":"owner","createdAt":date(t)?}]}))
}

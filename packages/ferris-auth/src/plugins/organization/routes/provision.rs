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
    let result = create(adapter, &tx, owner_id, name, slug, enabled.then_some(TeamDates::Legacy)).await;
    if result.is_ok() {
        tx.commit().await?
    } else {
        tx.rollback().await?
    }
    result
}

pub(super) fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 128
        && slug
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

pub(super) async fn create(
    adapter: Adapter,
    db: &Connection,
    user: &str,
    name: &str,
    slug: &str,
    team_dates: Option<TeamDates>,
) -> Result<Value> {
    if name.trim().is_empty() || name.len() > 128 || !valid_slug(slug) {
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
    if adapter
        .execute(db, Operation::Org(Op::Create(&o, name, slug, t)))
        .await?
        != 1
    {
        return Err(err(500, "DATABASE_ERROR"));
    }
    if adapter
        .execute(db, Operation::Org(Op::AddOwner(&m, &o, user, t)))
        .await?
        != 1
    {
        return Err(err(500, "DATABASE_ERROR"));
    }
    if let Some(dates) = team_dates {
        let team = teams::create(adapter, db, &o, name, dates).await?;
        teams::add(adapter, db, team["id"].as_str().unwrap(), user).await?;
    }
    Ok(json!({"id":o,"name":name,"slug":slug,"createdAt":date(t)?,
        "members":[{"id":m,"userId":user,"organizationId":o,"role":"owner","createdAt":date(t)?}]}))
}

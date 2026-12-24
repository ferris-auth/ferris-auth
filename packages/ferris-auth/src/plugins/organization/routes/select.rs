use super::*;

pub(super) async fn switch(
    adapter: Adapter,
    db: &Connection,
    user: &str,
    session: &str,
    from: &str,
    teams: bool,
    body: &Value,
) -> Result<Value> {
    // The strict profile always requires an eligible active membership.
    let id = body.get("organizationId").filter(|x| !x.is_null());
    let slug = body.get("organizationSlug").filter(|x| !x.is_null());
    if id.is_none() && slug.is_none() {
        return Err(err(400, "ORGANIZATION_NOT_FOUND"));
    }
    let orgs = org::start(adapter, db, session, user, "/organization/list", body).await?;
    let Some(target) = orgs.as_array().and_then(|list| {
        list.iter()
            .find(|v| id.is_none_or(|key| v["id"] == *key) && slug.is_none_or(|key| v["slug"] == *key))
    }) else {
        return Err(err(403, "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION"));
    };
    let to = input(target, "id")?;
    let op = Op::SwitchOrg {
        session,
        user,
        from,
        to,
        teams,
        at: now(),
    };
    if adapter.execute(db, Operation::Org(op)).await? != 1 {
        return Err(err(401, "UNAUTHORIZED"));
    }
    // Fail closed on a stale, ignored or disallowed transition.
    let actor = adapter
        .query(db, Operation::Org(Op::Actor(session, now())))
        .await?
        .next()
        .await?
        .ok_or(err(401, "UNAUTHORIZED"))?;
    if actor.get::<String>(0)? != user || actor.get::<String>(1)? != to {
        return Err(err(401, "UNAUTHORIZED"));
    }
    Ok(target.clone())
}

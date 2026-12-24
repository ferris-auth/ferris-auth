use super::*;
pub(super) async fn list(
    adapter: Adapter,
    db: &Connection,
    a: &Actor,
    path: &str,
) -> Result<Value> {
    let one = path == "/organization/get-active-member";
    let mut rows = adapter
        .query(db, Operation::Org(Op::Members(&a.org, one, &a.user)))
        .await?;
    let mut all = vec![];
    while let Some(r) = rows.next().await? {
        let user = r.get::<String>(1)?;
        let member = json!({"id":r.get::<String>(0)?,"organizationId":a.org,
           "userId":user,"role":r.get::<String>(2)?,"createdAt":date(r.get::<i64>(3)?)?,
           "user":{"id":user,"name":r.get::<String>(4)?,"email":r.get::<String>(5)?,
             "image":r.get::<Option<String>>(6)?}});
        if one {
            return Ok(member);
        }
        all.push(member)
    }
    if one {
        return Err(err(400, "MEMBER_NOT_FOUND"));
    }
    Ok(json!({"members":all,"total":all.len()}))
}
// Reconfirm the current tenant only. Switching requires host policy.
pub(super) async fn select(
    adapter: Adapter,
    db: &Connection,
    a: &Actor,
    b: &Value,
) -> Result<Value> {
    if input(b, "organizationId")? != a.org {
        return Err(err(403, "FORBIDDEN"));
    }
    let all = org::start(adapter, db, "", &a.user, "/organization/list", b).await?;
    all.as_array()
        .and_then(|list| list.iter().find(|v| v["id"] == a.org))
        .cloned()
        .ok_or(err(400, "ORGANIZATION_NOT_FOUND"))
}
pub(super) async fn team(adapter: Adapter, db: &Connection, a: &Actor, id: &str) -> Result<Value> {
    let mut rows = adapter
        .query(db, Operation::Org(Op::TeamMembers(id, &a.org)))
        .await?;
    let mut all = vec![];
    let mut allowed = false;
    while let Some(r) = rows.next().await? {
        let user = r.get::<String>(1)?;
        allowed |= user == a.user;
        all.push(json!({"id":r.get::<String>(0)?,"userId":user,"teamId":id,"createdAt":r.get::<Option<i64>>(2)?.map(date).transpose()?}));
    }
    if !allowed {
        return Err(err(400, "USER_IS_NOT_A_MEMBER_OF_THE_TEAM"));
    }
    Ok(json!(all))
}

use super::*;

pub(super) async fn start(
    adapter: Adapter,
    db: &Connection,
    _session: &str,
    user: &str,
    path: &str,
    _b: &Value,
) -> Result<Value> {
    if path == "/organization/create" {
        return Err(err(403, "YOU_ARE_NOT_ALLOWED_TO_CREATE_A_NEW_ORGANIZATION"));
    }
    let mut rows = adapter.query(db, Operation::Org(Op::Organizations(user))).await?;
    let mut out = vec![];
    while let Some(r) = rows.next().await? {
        out.push(json!({"id":r.get::<String>(0)?,"name":r.get::<String>(1)?,
            "logo":r.get::<Option<String>>(4)?,"metadata":r.get::<Option<String>>(5)?,"slug":r.get::<String>(2)?,"createdAt":date(r.get::<i64>(3)?)?}));
    }
    Ok(json!(out))
}

pub(super) async fn remove(
    adapter: Adapter,
    db: &Connection,
    a: &Actor,
    b: &Value,
    enabled: bool,
) -> Result<Value> {
    if !matches!(a.role.as_str(), "owner" | "admin") {
        return Err(err(401, "YOU_ARE_NOT_ALLOWED_TO_DELETE_THIS_MEMBER"));
    }
    let mid = input(b, "memberIdOrEmail")?;
    let row = adapter
        .query(db, Operation::Org(Op::Target(&a.org, mid)))
        .await?
        .next()
        .await?
        .ok_or(err(400, "MEMBER_NOT_FOUND"))?;
    let user = row.get::<String>(0)?;
    let role = row.get::<String>(1)?;
    if role == "owner" {
        return Err(err(400, "YOU_CANNOT_LEAVE_THE_ORGANIZATION_AS_THE_ONLY_OWNER"));
    }
    let by_email = mid.contains('@');
    let mid = row.get::<String>(2)?;
    let org = a.org.as_str();
    let mut member = json!({"id":mid,"role":role,"organizationId":org,"userId":user,
      "createdAt":date(row.get(3)?)?});
    if by_email {
        member["user"] = json!({"id":user,"name":row.get::<String>(4)?,"email":row.get::<String>(5)?,
          "image":row.get::<Option<String>>(6)?});
    }
    drop(row);
    erase(adapter, db, &user, org, &mid, enabled).await?;
    Ok(json!({"member":member}))
}
pub(super) async fn erase(
    adapter: Adapter,
    db: &Connection,
    user: &str,
    org: &str,
    mid: &str,
    enabled: bool,
) -> Result<()> {
    if enabled {
        adapter
            .execute(db, Operation::Org(Op::ClearTeams(user, org)))
            .await?;
    }
    adapter
        .execute(db, Operation::Org(Op::ClearSessions(user, org)))
        .await?;
    if adapter.execute(db, Operation::Org(Op::Remove(mid, org))).await? != 1 {
        return Err(err(400, "MEMBER_NOT_FOUND"));
    }
    Ok(())
}

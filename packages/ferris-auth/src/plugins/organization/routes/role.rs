use super::*;

// Check the remaining human owners inside the same write transaction.
// A suspended or virtual owner cannot be the sole fallback.
async fn successor(adapter: Adapter, db: &Connection, a: &Actor, subject: &str) -> Result<bool> {
    let mut rows = adapter
        .query(db, Operation::Org(Op::Members(&a.org, false, &a.user)))
        .await?;
    let mut ids = Vec::new();
    while let Some(r) = rows.next().await? {
        let id = r.get::<String>(1)?;
        if id != subject && r.get::<String>(2)? == "owner" {
            ids.push(id);
        }
    }
    drop(rows);
    for id in ids {
        if human(adapter, db, &id).await? {
            return Ok(true);
        }
    }
    Ok(false)
}

async fn human(adapter: Adapter, db: &Connection, id: &str) -> Result<bool> {
    Ok(adapter
        .query(db, Operation::Org(Op::Owner(id)))
        .await?
        .next()
        .await?
        .is_some())
}

pub(super) async fn leave(
    adapter: Adapter,
    db: &Connection,
    a: &Actor,
    b: &Value,
    teams: bool,
) -> Result<Value> {
    if input(b, "organizationId")? != a.org {
        return Err(err(403, "FORBIDDEN"));
    }
    if a.role == "owner" && !successor(adapter, db, a, &a.user).await? {
        return Err(err(400, "YOU_CANNOT_LEAVE_THE_ORGANIZATION_AS_THE_ONLY_OWNER"));
    }
    let me = members::list(adapter, db, a, "/organization/get-active-member", b).await?;
    org::erase(adapter, db, &a.user, &a.org, input(&me, "id")?, teams).await?;
    Ok(me)
}

pub(super) async fn change(adapter: Adapter, db: &Connection, a: &Actor, b: &Value) -> Result<Value> {
    const DENY: &str = "YOU_ARE_NOT_ALLOWED_TO_UPDATE_THIS_MEMBER";
    a.require_admin(DENY)?;
    let id = input(b, "memberId")?;
    if id.contains('@') {
        return Err(err(400, "MEMBER_NOT_FOUND"));
    }
    let role = match &b["role"] {
        Value::Array(items) if items.len() == 1 => items[0].as_str(),
        v => v.as_str(),
    };
    let Some(role @ ("owner" | "admin" | "member")) = role else {
        return Err(err(400, "ROLE_NOT_FOUND"));
    };
    let org = &a.org;
    let row = adapter
        .query(db, Operation::Org(Op::Target(org, id)))
        .await?
        .next()
        .await?
        .ok_or(err(400, "MEMBER_NOT_FOUND"))?;
    let user = row.get::<String>(0)?;
    let previous = row.get::<String>(1)?;
    let created = date(row.get(3)?)?;
    drop(row);
    if (role == "owner" || previous == "owner") && a.role != "owner" {
        return Err(err(403, DENY));
    }
    if role != "member" && !human(adapter, db, &user).await? {
        return Err(err(403, DENY));
    }
    if previous == "owner" && role != "owner" && !successor(adapter, db, a, &user).await? {
        return Err(err(400, "YOU_CANNOT_LEAVE_THE_ORGANIZATION_WITHOUT_AN_OWNER"));
    }
    if previous != role {
        let write = Operation::Org(Op::SetRole(id, org, role));
        if adapter.execute(db, write).await? != 1 {
            return Err(err(400, "MEMBER_NOT_FOUND"));
        }
        adapter
            .execute(db, Operation::Org(Op::ClearSessions(&user, org)))
            .await?;
    }
    Ok(json!({"id":id,"userId":user,"organizationId":org,"role":role,"createdAt":created}))
}

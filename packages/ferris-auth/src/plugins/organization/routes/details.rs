use super::*;

pub(super) async fn read(
    adapter: Adapter,
    db: &Connection,
    a: &Actor,
    body: &Value,
    path: &str,
    enabled: bool,
) -> Result<Value> {
    if path == "/organization/list-invitations" {
        a.require_admin("YOU_ARE_NOT_ALLOWED_TO_LIST_INVITATIONS")?;
        return invitations(adapter, db, a, enabled).await;
    }
    let out = members::select(adapter, db, a, &json!({"organizationId":a.org})).await?;
    if path == "/organization/get-organization" {
        return Ok(out);
    }
    full(adapter, db, a, body, enabled, out).await
}

pub(super) async fn full(
    adapter: Adapter,
    db: &Connection,
    a: &Actor,
    body: &Value,
    enabled: bool,
    mut out: Value,
) -> Result<Value> {
    let limit = match body.get("membersLimit") {
        Some(v) => json!({"limit":v}),
        None => json!({}),
    };
    let mut list = members::list(adapter, db, a, "/organization/list-members", &limit).await?;
    out["members"] = list["members"].take();
    out["invitations"] = invitations(adapter, db, a, enabled).await?;
    if enabled {
        out["teams"] = teams::list(adapter, db, &a.org, true).await?;
    }
    Ok(out)
}

async fn invitations(adapter: Adapter, db: &Connection, a: &Actor, teams: bool) -> Result<Value> {
    let mut list = vec![];
    if matches!(a.role.as_str(), "admin" | "owner") {
        let mut rows = adapter
            .query(db, Operation::Org(Op::Invitations(&a.org, teams)))
            .await?;
        while let Some(row) = rows.next().await? {
            let role = row.get::<Option<String>>(2)?;
            if a.role != "owner"
                && role
                    .as_ref()
                    .is_some_and(|s| s.split(',').any(|r| r.trim() == "owner"))
            {
                continue;
            }
            let mut invite = json!({
                "organizationId":a.org, "id":row.get::<String>(0)?,
                "email":row.get::<String>(1)?, "role":role,
                "status":row.get::<String>(3)?, "inviterId":row.get::<String>(4)?,
                "createdAt":date(row.get(5)?)?, "expiresAt":date(row.get(6)?)?
            });
            if teams {
                invite["teamId"] = json!(row.get::<Option<String>>(7)?);
            }
            list.push(invite);
        }
    }
    Ok(Value::Array(list))
}

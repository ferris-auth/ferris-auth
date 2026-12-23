use super::*;

pub(super) async fn start(
    db: &Connection,
    _session: &str,
    user: &str,
    path: &str,
    _b: &Value,
) -> Result<Value> {
    if path == "/organization/create" {
        return Err(err(403, "YOU_ARE_NOT_ALLOWED_TO_CREATE_A_NEW_ORGANIZATION"));
    }
    let mut rows = db
        .query(
            "SELECT o.id,o.name,o.slug,o.createdAt,o.logo,o.metadata FROM organization o
        JOIN member m ON m.organizationId=o.id WHERE m.userId=? ORDER BY o.id",
            [user],
        )
        .await?;
    let mut out = vec![];
    while let Some(r) = rows.next().await? {
        out.push(json!({"id":r.get::<String>(0)?,"name":r.get::<String>(1)?,
            "logo":r.get::<Option<String>>(4)?,"metadata":r.get::<Option<String>>(5)?,"slug":r.get::<String>(2)?,"createdAt":date(r.get::<i64>(3)?)?}));
    }
    Ok(json!(out))
}

pub(super) async fn remove(db: &Connection, a: &Actor, b: &Value, enabled: bool) -> Result<Value> {
    a.require_admin("YOU_ARE_NOT_ALLOWED_TO_DELETE_THIS_MEMBER")?;
    let mid = input(b, "memberIdOrEmail")?;
    let row = db
        .query(
            "SELECT userId,role FROM member WHERE organizationId=? AND id=?",
            params![a.org.as_str(), mid],
        )
        .await?
        .next()
        .await?
        .ok_or(err(400, "MEMBER_NOT_FOUND"))?;
    let user = row.get::<String>(0)?;
    let role = row.get::<String>(1)?;
    if role == "owner" {
        return Err(err(
            400,
            "YOU_CANNOT_LEAVE_THE_ORGANIZATION_AS_THE_ONLY_OWNER",
        ));
    }
    let org = a.org.as_str();
    if enabled {
        db.execute(
            "DELETE FROM teamMember WHERE userId=? AND teamId IN
        (SELECT id FROM team WHERE organizationId=?)",
            params![user.as_str(), org],
        )
        .await?;
    }
    db.execute(
        "DELETE FROM session WHERE userId=? AND activeOrganizationId=?",
        params![user.as_str(), org],
    )
    .await?;
    db.execute(
        "DELETE FROM member WHERE id=? AND organizationId=?",
        params![mid, org],
    )
    .await?;
    Ok(json!({"member":{"id":mid,"role":role,"organizationId":org,"userId":user}}))
}

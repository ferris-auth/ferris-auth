use super::*;
pub(super) async fn list(db: &Connection, a: &Actor, path: &str) -> Result<Value> {
    let one = path == "/organization/get-active-member";
    let mut rows = db
        .query(
            "SELECT m.id,m.userId,m.role,m.createdAt,u.name,u.email,u.image
        FROM member m JOIN user u ON m.userId=u.id WHERE m.organizationId=? AND
        (?=0 OR m.userId=?) ORDER BY m.id",
            params![a.org.as_str(), one as i64, a.user.as_str()],
        )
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
pub(super) async fn select(db: &Connection, a: &Actor, b: &Value) -> Result<Value> {
    if input(b, "organizationId")? != a.org {
        return Err(err(403, "FORBIDDEN"));
    }
    let all = org::start(db, "", &a.user, "/organization/list", b).await?;
    all.as_array()
        .and_then(|list| list.iter().find(|v| v["id"] == a.org))
        .cloned()
        .ok_or(err(400, "ORGANIZATION_NOT_FOUND"))
}
pub(super) async fn team(db: &Connection, a: &Actor, id: &str) -> Result<Value> {
    let mut rows = db
        .query(
            "SELECT tm.id,tm.userId,tm.createdAt FROM teamMember tm
        JOIN team t ON tm.teamId=t.id JOIN member m ON m.userId=tm.userId
        AND m.organizationId=t.organizationId WHERE tm.teamId=? AND t.organizationId=?",
            [id, a.org.as_str()],
        )
        .await?;
    let mut all = vec![];
    let mut allowed = false;
    while let Some(r) = rows.next().await? {
        let user = r.get::<String>(1)?;
        allowed |= user == a.user;
        all.push(json!({"id":r.get::<String>(0)?,"userId":user,"teamId":id,"createdAt":date(r.get::<i64>(2)?)?}));
    }
    if !allowed {
        return Err(err(400, "USER_IS_NOT_A_MEMBER_OF_THE_TEAM"));
    }
    Ok(json!(all))
}

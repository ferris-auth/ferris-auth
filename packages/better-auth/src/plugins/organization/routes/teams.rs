use super::*;
pub(super) async fn create(db: &Connection, o: &str, name: &str) -> Result<Value> {
    let (team, t) = (id(), now());
    db.execute(
        "INSERT INTO team(id,organizationId,name,createdAt,updatedAt,memberCount)
        VALUES(?,?,?,?,?,0)",
        params![team.as_str(), o, name, t, t],
    )
    .await?;
    Ok(json!({"id":team,"organizationId":o,"name":name,"createdAt":date(t)?,"updatedAt":date(t)?}))
}
pub(super) async fn add(db: &Connection, team: &str, user: &str) -> Result<Value> {
    let key = hash(&json!([team, user]).to_string());
    db.execute(
        "INSERT INTO teamMember(id,teamId,userId,membershipKey,createdAt)
        VALUES(?,?,?,?,?) ON CONFLICT DO NOTHING",
        params![id(), team, user, key, now()],
    )
    .await?;
    let row = db
        .query(
            "SELECT id,createdAt FROM teamMember WHERE teamId=? AND userId=?",
            [team, user],
        )
        .await?
        .next()
        .await?
        .ok_or(err(500, "DATABASE_ERROR"))?;
    Ok(
        json!({"id":row.get::<String>(0)?,"createdAt":date(row.get::<i64>(1)?)?,
        "teamId":team,"userId":user}),
    )
}
pub(super) async fn route(db: &Connection, a: &Actor, path: &str, b: &Value) -> Result<Value> {
    let o = a.org.as_str();
    match path {
        "/organization/list-team-members" => {
            return members::team(db, a, input(b, "teamId")?).await;
        }
        "/organization/list-teams" => {
            let mut rows = db
                .query(
                    "SELECT id,name,createdAt,updatedAt FROM team
                WHERE organizationId=? ORDER BY id",
                    [o],
                )
                .await?;
            let mut teams = vec![];
            while let Some(row) = rows.next().await? {
                teams.push(
                    json!({"id":row.get::<String>(0)?,"name":row.get::<String>(1)?,
                    "organizationId":o,"createdAt":date(row.get::<i64>(2)?)?,
                    "updatedAt":row.get::<Option<i64>>(3)?.map(date).transpose()?}),
                );
            }
            return Ok(json!(teams));
        }
        "/organization/create-team" => {
            a.require_admin("YOU_ARE_NOT_ALLOWED_TO_CREATE_TEAMS_IN_THIS_ORGANIZATION")?;
            return create(db, o, input(b, "name")?).await;
        }
        "/organization/update-team" => {
            a.require_admin("YOU_ARE_NOT_ALLOWED_TO_UPDATE_THIS_TEAM")?
        }
        "/organization/add-team-member" => {
            a.require_admin("YOU_ARE_NOT_ALLOWED_TO_CREATE_A_NEW_TEAM_MEMBER")?
        }
        "/organization/remove-team-member" => {
            a.require_admin("YOU_ARE_NOT_ALLOWED_TO_REMOVE_A_TEAM_MEMBER")?
        }
        _ => return Err(err(404, "NOT_FOUND")),
    }
    let team = input(b, "teamId")?;
    db.query(
        "SELECT id FROM team WHERE id=? AND organizationId=?",
        [team, o],
    )
    .await?
    .next()
    .await?
    .ok_or(err(400, "TEAM_NOT_FOUND"))?;
    team_change::change(db, o, team, path, b).await
}

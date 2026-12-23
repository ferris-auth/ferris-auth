use super::*;
pub(super) async fn change(
    db: &Connection,
    o: &str,
    team: &str,
    path: &str,
    b: &Value,
) -> Result<Value> {
    if path == "/organization/update-team" {
        let name = input(&b["data"], "name")?;
        let t = now();
        db.execute(
            "UPDATE team SET name=?,updatedAt=? WHERE id=? AND organizationId=?",
            params![name, t, team, o],
        )
        .await?;
        let created = db
            .query("SELECT createdAt FROM team WHERE id=?", [team])
            .await?
            .next()
            .await?
            .ok_or(err(400, "TEAM_NOT_FOUND"))?
            .get(0)?;
        return Ok(
            json!({"id":team,"name":name,"organizationId":o,"createdAt":date(created)?,"updatedAt":date(t)?}),
        );
    }
    let user = input(b, "userId")?;
    db.query(
        "SELECT id FROM member WHERE organizationId=? AND userId=?",
        [o, user],
    )
    .await?
    .next()
    .await?
    .ok_or(err(400, "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION"))?;
    if path == "/organization/add-team-member" {
        return teams::add(db, team, user).await;
    }
    if db
        .execute(
            "DELETE FROM teamMember WHERE teamId=? AND userId=?",
            [team, user],
        )
        .await?
        == 1
    {
        db.execute(
            "UPDATE session SET activeTeamId=NULL WHERE userId=? AND activeTeamId=?
            AND activeOrganizationId=?",
            [user, team, o],
        )
        .await?;
    }
    Ok(json!({"message":"Team member removed successfully."}))
}

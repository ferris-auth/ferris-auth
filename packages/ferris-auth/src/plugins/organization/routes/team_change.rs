use super::*;
pub(super) async fn change(
    adapter: Adapter,
    db: &Connection,
    o: &str,
    team: &str,
    path: &str,
    b: &Value,
    options: OrganizationOptions,
) -> Result<Value> {
    if path == "/organization/update-team" {
        let name = input(&b["data"], "name")?;
        limits::name(adapter, db, o, name, Some(team), options).await?;
        let t = now();
        if adapter
            .execute(db, Operation::Org(Op::Rename(name, t, team, o)))
            .await?
            != 1
        {
            return Err(err(500, "DATABASE_ERROR"));
        }
        let created = adapter
            .query(db, Operation::Org(Op::Created(team)))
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
    adapter
        .query(db, Operation::Org(Op::Member(o, user)))
        .await?
        .next()
        .await?
        .ok_or(err(400, "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION"))?;
    if path == "/organization/add-team-member" {
        limits::seat(adapter, db, o, team, Some(user), options).await?;
        return teams::add(adapter, db, team, user).await;
    }
    if adapter
        .execute(db, Operation::Org(Op::DropMember(team, user)))
        .await?
        != 1
    {
        return Err(err(400, "USER_IS_NOT_A_MEMBER_OF_THE_TEAM"));
    }
    adapter
        .execute(db, Operation::Org(Op::ClearActive(user, team, o)))
        .await?;
    Ok(json!({"message":"Team member removed successfully."}))
}

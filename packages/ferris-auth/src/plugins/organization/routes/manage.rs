use super::*;

pub(super) async fn teams_of(adapter: Adapter, db: &Connection, a: &Actor, b: &Value) -> Result<Value> {
    let id = if b.get("userId").is_some() {
        input(b, "userId")?
    } else {
        &a.user
    };
    if id != a.user {
        a.require_admin("YOU_ARE_NOT_ALLOWED_TO_UPDATE_THIS_MEMBER")?;
        adapter
            .query(db, Operation::Org(Op::Member(&a.org, id)))
            .await?
            .next()
            .await?
            .ok_or(err(400, "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION"))?;
    }
    let mut rows = adapter
        .query(db, Operation::Org(Op::UserTeams(&a.org, id)))
        .await?;
    let mut list = vec![];
    while let Some(row) = rows.next().await? {
        list.push(json!({"id":row.get::<String>(0)?,"name":row.get::<String>(1)?,
            "organizationId":a.org,"createdAt":date(row.get::<i64>(2)?)?,
            "updatedAt":row.get::<Option<i64>>(3)?.map(date).transpose()?}));
    }
    Ok(json!(list))
}

pub(super) async fn remove_team(
    adapter: Adapter,
    db: &Connection,
    a: &Actor,
    b: &Value,
    allow_all: bool,
) -> Result<Value> {
    a.require_admin("YOU_ARE_NOT_ALLOWED_TO_DELETE_TEAMS_IN_THIS_ORGANIZATION")?;
    let team = input(b, "teamId")?;
    let org = &a.org;
    let mut others = false;
    let mut found = false;
    let mut rows = adapter.query(db, Operation::Org(Op::Teams(org))).await?;
    while let Some(row) = rows.next().await? {
        let this = row.get::<String>(0)? == team;
        found |= this;
        others |= !this;
    }
    drop(rows);
    if !found {
        return Err(err(400, "TEAM_NOT_FOUND"));
    }
    if !others && !allow_all {
        return Err(err(400, "UNABLE_TO_REMOVE_LAST_TEAM"));
    }
    for op in [
        Op::DetachInvites(team, org),
        Op::DetachSessions(team, org),
        Op::DropSeats(team),
    ] {
        adapter.execute(db, Operation::Org(op)).await?;
    }
    if adapter
        .execute(db, Operation::Org(Op::DropTeam(team, org)))
        .await?
        != 1
    {
        return Err(err(400, "TEAM_NOT_FOUND"));
    }
    Ok(json!({"message":"Team removed successfully."}))
}

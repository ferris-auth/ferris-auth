use super::*;

pub(super) async fn list(
    adapter: Adapter, db: &Connection, org: &str, include_count: bool,
) -> Result<Value> {
    let mut rows = adapter.query(db, Operation::Org(Op::Teams(org))).await?;
    let mut teams = Vec::new();
    while let Some(row) = rows.next().await? {
        let mut team = json!({
            "id": row.get::<String>(0)?,
            "name": row.get::<String>(1)?,
            "organizationId": org,
            "createdAt": date(row.get::<i64>(2)?)?,
            "updatedAt": row.get::<Option<i64>>(3)?.map(date).transpose()?,
        });
        if include_count {
            team["memberCount"] = json!(row.get::<i64>(4)?);
        }
        teams.push(team);
    }
    Ok(json!(teams))
}

pub(super) async fn create(adapter: Adapter, db: &Connection, o: &str, name: &str, dates: TeamDates) -> Result<Value> {
    let (team, t) = (id(), now());
    let updated = (dates == TeamDates::Legacy).then_some(t);
    if adapter
        .execute(db, Operation::Org(Op::NewTeamWithDate(&team, o, name, t, updated)))
        .await?
        != 1
    {
        return Err(err(500, "DATABASE_ERROR"));
    }
    Ok(json!({"id":team,"organizationId":o,"name":name,"createdAt":date(t)?,"updatedAt":updated.map(date).transpose()?}))
}
pub(super) async fn add(adapter: Adapter, db: &Connection, team: &str, user: &str) -> Result<Value> {
    let key = hash(&json!([team, user]).to_string());
    adapter
        .execute(db, Operation::Org(Op::Add(&id(), team, user, &key, now())))
        .await?;
    let row = adapter
        .query(db, Operation::Org(Op::Membership(team, user)))
        .await?
        .next()
        .await?
        .ok_or(err(500, "DATABASE_ERROR"))?;
    Ok(
        json!({"id":row.get::<String>(0)?,"createdAt":row.get::<Option<i64>>(1)?.map(date).transpose()?,
        "teamId":team,"userId":user}),
    )
}
pub(super) async fn route(
    adapter: Adapter,
    db: &Connection,
    a: &Actor,
    path: &str,
    b: &Value,
    options: OrganizationOptions,
) -> Result<Value> {
    let o = a.org.as_str();
    match path {
        "/organization/list-user-teams" => return manage::teams_of(adapter, db, a, b).await,
        "/organization/remove-team" => {
            return manage::remove_team(adapter, db, a, b, options.allow_removing_all_teams).await;
        }
        "/organization/list-team-members" => {
            let team = b["teamId"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or(err(400, "YOU_DO_NOT_HAVE_AN_ACTIVE_TEAM"))?;
            adapter
                .query(db, Operation::Org(Op::Team(team, o)))
                .await?
                .next()
                .await?
                .ok_or(err(400, "TEAM_NOT_FOUND"))?;
            return members::team(adapter, db, a, team).await;
        }
        "/organization/list-teams" => return list(adapter, db, o, false).await,
        "/organization/create-team" => {
            a.require_admin("YOU_ARE_NOT_ALLOWED_TO_CREATE_TEAMS_IN_THIS_ORGANIZATION")?;
            let name = input(b, "name")?;
            limits::name(adapter, db, o, name, None, options).await?;
            return create(adapter, db, o, name, TeamDates::Legacy).await;
        }
        "/organization/update-team" => a.require_admin("YOU_ARE_NOT_ALLOWED_TO_UPDATE_THIS_TEAM")?,
        "/organization/add-team-member" => {
            a.require_admin("YOU_ARE_NOT_ALLOWED_TO_CREATE_A_NEW_TEAM_MEMBER")?
        }
        "/organization/remove-team-member" => a.require_admin("YOU_ARE_NOT_ALLOWED_TO_REMOVE_A_TEAM_MEMBER")?,
        _ => return Err(err(404, "NOT_FOUND")),
    }
    let team = input(b, "teamId")?;
    adapter
        .query(db, Operation::Org(Op::Team(team, o)))
        .await?
        .next()
        .await?
        .ok_or(err(400, "TEAM_NOT_FOUND"))?;
    team_change::change(adapter, db, o, team, path, b, options).await
}

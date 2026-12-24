use super::*;
mod edit;

pub(super) async fn create(
    adapter: Adapter,
    db: &Connection,
    user: &str,
    session: &str,
    active: Option<&str>,
    b: &Value,
    options: OrganizationOptions,
    dates: TeamDates,
) -> Result<Value> {
    if !options.allow_user_to_create_organization {
        return Err(err(403, "YOU_ARE_NOT_ALLOWED_TO_CREATE_A_NEW_ORGANIZATION"));
    }
    let keep = match b.get("keepCurrentActiveOrganization") {
        None => false,
        Some(Value::Bool(v)) => *v,
        _ => return Err(err(400, "VALIDATION_ERROR")),
    };
    if let Some(limit) = options.organization_limit {
        let orgs = org::list(adapter, db, user).await?;
        if orgs.as_array().unwrap().len() >= limit {
            return Err(err(403, "YOU_HAVE_REACHED_THE_MAXIMUM_NUMBER_OF_ORGANIZATIONS"));
        }
    }
    if options.teams && options.default_team {
        if options.maximum_teams == Some(0) {
            return Err(err(400, "YOU_HAVE_REACHED_THE_MAXIMUM_NUMBER_OF_TEAMS"));
        }
        if options.maximum_members_per_team == Some(0) {
            return Err(err(403, "TEAM_MEMBER_LIMIT_REACHED"));
        }
        if input(b, "name")?.trim().chars().count() > 64 {
            return Err(err(400, "VALIDATION_ERROR"));
        }
    }
    let mut made = provision::create(
        adapter,
        db,
        user,
        input(b, "name")?,
        input(b, "slug")?,
        options.teams.then_some(dates).filter(|_| options.default_team),
    )
    .await?;
    made["logo"] = Value::Null;
    if b.get("metadata").is_some() || b.get("logo").is_some() {
        made = edit::apply(adapter, db, made, b).await?;
    }
    if !keep {
        let from = active.ok_or(err(400, "NO_ACTIVE_ORGANIZATION"))?;
        let target = json!({"organizationId":made["id"]});
        select::switch(adapter, db, user, session, from, options.teams, &target).await?;
        if options.active_teams && options.teams && options.default_team {
            let actor = Actor {
                user: user.to_owned(),
                org: input(&made, "id")?.to_owned(),
                role: "owner".to_owned(),
            };
            let mine = manage::teams_of(adapter, db, &actor, &Value::Null).await?;
            active::choose(adapter, db, session, &actor, Some(input(&mine[0], "id")?)).await?;
        }
    }
    Ok(made)
}

pub(super) async fn manage(
    adapter: Adapter,
    db: &Connection,
    a: &Actor,
    path: &str,
    b: &Value,
    options: OrganizationOptions,
) -> Result<Value> {
    let selected = json!({"organizationId":a.org});
    if path == "/organization/update" {
        a.require_admin("YOU_ARE_NOT_ALLOWED_TO_UPDATE_THIS_ORGANIZATION")?;
        let row = members::select(adapter, db, a, &selected).await?;
        return edit::apply(adapter, db, row, &b["data"]).await;
    }
    if options.disable_organization_deletion {
        return Err(err(404, "ORGANIZATION_DELETION_DISABLED"));
    }
    input(b, "organizationId")?;
    if a.role != "owner" {
        return Err(err(403, "YOU_ARE_NOT_ALLOWED_TO_DELETE_THIS_ORGANIZATION"));
    }
    let row = members::select(adapter, db, a, &selected).await?;
    // The bootstrap organization anchors the strict membership profile.
    let delete = Operation::Org(Op::Lifecycle(Change::Delete(&a.org)));
    if adapter.execute(db, delete).await? != 1 {
        return Err(err(403, "YOU_ARE_NOT_ALLOWED_TO_DELETE_THIS_ORGANIZATION"));
    }
    Ok(row)
}
pub(super) mod member;

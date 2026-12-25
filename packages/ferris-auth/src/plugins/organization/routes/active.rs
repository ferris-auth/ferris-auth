use super::*;

async fn read(adapter: Adapter, db: &Connection, session: &str, a: &Actor) -> Result<Option<String>> {
    let get = Change::Active(session, &a.user, &a.org, now());
    let row = adapter
        .query(db, Operation::Org(Op::Lifecycle(get)))
        .await?
        .next()
        .await?
        .ok_or(err(401, "UNAUTHORIZED"))?;
    Ok(row.get(0)?)
}

pub(super) async fn choose(
    adapter: Adapter,
    db: &Connection,
    session: &str,
    a: &Actor,
    team: Option<&str>,
) -> Result<Value> {
    let mut result = Value::Null;
    if let Some(team) = team {
        adapter
            .query(db, Operation::Org(Op::Team(team, &a.org)))
            .await?
            .next()
            .await?
            .ok_or(err(400, "TEAM_NOT_FOUND"))?;
        let mine = manage::teams_of(adapter, db, a, &Value::Null).await?;
        result = mine
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["id"] == team)
            .cloned()
            .ok_or(err(403, "USER_IS_NOT_A_MEMBER_OF_THE_TEAM"))?;
    }
    let op = Change::Choose(session, &a.user, &a.org, team, now());
    if adapter.execute(db, Operation::Org(Op::Lifecycle(op))).await? != 1
        || read(adapter, db, session, a).await?.as_deref() != team
    {
        return Err(err(401, "UNAUTHORIZED"));
    }
    Ok(result)
}

pub(super) async fn route(
    adapter: Adapter,
    db: &Connection,
    session: &str,
    a: &Actor,
    path: &str,
    b: &Value,
    options: OrganizationOptions,
) -> Result<Value> {
    match path {
        "/organization/set-active-team" => {
            let previous;
            let next = match b.get("teamId") {
                None => {
                    previous = read(adapter, db, session, a).await?;
                    previous.as_deref()
                }
                Some(Value::Null) => None,
                Some(_) => Some(input(b, "teamId")?),
            };
            return choose(adapter, db, session, a, next).await;
        }
        "/organization/list-team-members" if b.get("teamId").is_none() => {
            let id = read(adapter, db, session, a)
                .await?
                .ok_or(err(400, "YOU_DO_NOT_HAVE_AN_ACTIVE_TEAM"))?;
            return members::team(adapter, db, a, &id).await;
        }
        "/organization/remove-team" => {
            let team = input(b, "teamId")?;
            if read(adapter, db, session, a).await?.as_deref() == Some(team) {
                return Err(err(403, "YOU_ARE_NOT_ALLOWED_TO_DELETE_THIS_TEAM"));
            }
        }
        _ => {}
    }
    teams::route(adapter, db, a, path, b, options).await
}

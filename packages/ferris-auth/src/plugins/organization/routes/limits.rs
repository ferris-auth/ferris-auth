use super::*;

// These reads share the immediate/serializable transaction with the write.
// Count actual seats, including disabled users who still hold one.
pub(super) async fn seat(
    adapter: Adapter,
    db: &Connection,
    org: &str,
    team: &str,
    user: Option<&str>,
    opts: OrganizationOptions,
) -> Result<()> {
    let Some(limit) = opts.maximum_members_per_team else {
        return Ok(());
    };
    if let Some(user) = user {
        let mut rows = adapter
            .query(db, Operation::Org(Op::Membership(team, user)))
            .await?;
        if rows.next().await?.is_some() {
            return Ok(());
        }
    }
    let mut rows = adapter
        .query(db, Operation::Org(Op::TeamMembers(team, org)))
        .await?;
    let mut used = 0;
    while rows.next().await?.is_some() {
        used += 1;
    }
    if used >= limit {
        return Err(err(403, "TEAM_MEMBER_LIMIT_REACHED"));
    }
    Ok(())
}

pub(super) async fn name(
    adapter: Adapter,
    db: &Connection,
    org: &str,
    name: &str,
    editing: Option<&str>,
    opts: OrganizationOptions,
) -> Result<()> {
    if name.trim().is_empty() || name.trim().chars().count() > 64 || name.chars().any(char::is_control) {
        return Err(err(400, "VALIDATION_ERROR"));
    }
    let mut rows = adapter.query(db, Operation::Org(Op::Teams(org))).await?;
    let mut count = 0;
    while let Some(row) = rows.next().await? {
        count += 1;
        if Some(row.get::<String>(0)?.as_str()) != editing && row.get::<String>(1)?.eq_ignore_ascii_case(name) {
            return Err(err(400, "TEAM_NAME_ALREADY_EXISTS"));
        }
    }
    if editing.is_none() && opts.maximum_teams.is_some_and(|max| count >= max) {
        return Err(err(400, "YOU_HAVE_REACHED_THE_MAXIMUM_NUMBER_OF_TEAMS"));
    }
    Ok(())
}

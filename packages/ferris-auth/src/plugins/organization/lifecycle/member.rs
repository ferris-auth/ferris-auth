use super::*;

impl Configured {
    /// Server only. The caller supplies a trusted session, never a browser-provided role.
    pub async fn add_member_with(
        self,
        adapter: Adapter,
        db: &impl Source,
        session: &str,
        body: Value,
    ) -> Result<Value> {
        let tx = db
            .auth_connection()
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await?;
        let result = self.add_for_actor(adapter, &tx, session, body).await;
        if result.is_ok() {
            tx.commit().await?
        } else {
            tx.rollback().await?
        }
        result
    }

    async fn add_for_actor(
        self,
        adapter: Adapter,
        db: &Connection,
        session: &str,
        b: Value,
    ) -> Result<Value> {
        let a = self.actor(adapter, db, session, &b).await?;
        a.require_admin("FORBIDDEN")?;
        let role = input(&b, "role")?;
        if !matches!(role, "admin" | "member") && !(a.role == "owner" && role == "owner") {
            return Err(err(403, "FORBIDDEN"));
        }
        let team = b.get("teamId").map(|_| input(&b, "teamId")).transpose()?;
        join(adapter, db, &a.org, input(&b, "userId")?, role, team, self.0).await
    }
}

pub(in crate::plugins::organization) async fn join(
    adapter: Adapter,
    db: &Connection,
    org: &str,
    user: &str,
    role: &str,
    team: Option<&str>,
    options: OrganizationOptions,
) -> Result<Value> {
    let exists = |op| async move {
        Ok::<bool, ApiError>(
            adapter
                .query(db, Operation::Org(op))
                .await?
                .next()
                .await?
                .is_some(),
        )
    };
    if !exists(Op::Owner(user)).await? {
        return Err(err(400, "USER_NOT_FOUND"));
    }
    if exists(Op::Member(org, user)).await? {
        return Err(err(400, "USER_IS_ALREADY_A_MEMBER_OF_THIS_ORGANIZATION"));
    }
    if let Some(team) = team {
        if !options.teams || !exists(Op::Team(team, org)).await? {
            return Err(err(400, "TEAM_NOT_FOUND"));
        }
    }
    if let Some(team) = team {
        limits::seat(adapter, db, org, team, None, options).await?;
    }
    let count = adapter
        .query(db, Operation::Org(Op::Lifecycle(Change::Size(org))))
        .await?
        .next()
        .await?
        .ok_or(err(400, "ORGANIZATION_NOT_FOUND"))?
        .get::<i64>(0)?;
    if count as usize >= options.membership_limit {
        return Err(err(403, "ORGANIZATION_MEMBERSHIP_LIMIT_REACHED"));
    }
    let (id, at) = (id(), now());
    let op = Change::AddMember {
        id: &id,
        org,
        user,
        role,
        at,
    };
    if adapter.execute(db, Operation::Org(Op::Lifecycle(op))).await? != 1 {
        return Err(err(500, "DATABASE_ERROR"));
    }
    if let Some(team) = team {
        teams::add(adapter, db, team, user).await?;
    }
    Ok(json!({"id":id,"organizationId":org,"userId":user,"role":role,"createdAt":date(at)?}))
}

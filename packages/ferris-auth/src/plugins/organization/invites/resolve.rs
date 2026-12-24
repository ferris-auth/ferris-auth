use super::*;

impl Service<'_> {
    pub(super) async fn inviter(&self, v: &Value) -> Result<String> {
        let creator = input(v, "inviterId")?;
        let org = input(v, "organizationId")?;
        let deny = || err(400, "INVITER_IS_NO_LONGER_A_MEMBER_OF_THE_ORGANIZATION");
        self.adapter
            .query(self.db, Operation::Org(Op::Owner(creator)))
            .await?
            .next()
            .await?
            .ok_or_else(deny)?;
        let email = self.one(Task::Recipient(creator)).await?.get::<String>(0)?;
        let row = self
            .adapter
            .query(self.db, Operation::Org(Op::Target(org, &email)))
            .await?
            .next()
            .await?
            .ok_or_else(deny)?;
        let role = row.get::<String>(1)?;
        if row.get::<String>(0)? != creator
            || !(role == "owner" || role == "admin" && v["role"] != "owner")
            || date(row.get(3)?)?.as_str() > input(v, "createdAt")?
        {
            return Err(deny());
        }
        Ok(email)
    }

    pub(super) async fn accept(&self, mut invite: Value) -> Result<Value> {
        self.inviter(&invite).await?;
        let org = input(&invite, "organizationId")?;
        let role = input(&invite, "role")?;
        if !matches!(role, "member" | "admin" | "owner") {
            return Err(err(400, "ROLE_NOT_FOUND"));
        }
        let actor = self.actor;
        self.write(Task::Resolve(input(&invite, "id")?, org, "accepted"))
            .await?;
        let member = lifecycle::member::join(
            self.adapter,
            self.db,
            org,
            &actor.user,
            role,
            invite["teamId"].as_str(),
            self.options,
        )
        .await?;
        select::switch(
            self.adapter,
            self.db,
            &actor.user,
            self.session,
            &actor.org,
            self.options.teams,
            &json!({"organizationId":org}),
        )
        .await?;
        if self.options.active_teams
            && let Some(team) = invite["teamId"].as_str()
        {
            let a = Actor {
                user: actor.user.clone(),
                org: org.to_owned(),
                role: role.to_owned(),
            };
            active::choose(self.adapter, self.db, self.session, &a, Some(team)).await?;
        }
        invite["status"] = json!("accepted");
        Ok(json!({"invitation":invite,"member":member}))
    }
}

use super::*;
impl Configured {
    pub(super) async fn actor(
        self,
        adapter: Adapter,
        db: &Connection,
        session: &str,
        b: &Value,
    ) -> Result<Actor> {
        let row = adapter
            .query(db, Operation::Org(Op::Actor(session, now())))
            .await?
            .next()
            .await?
            .ok_or(err(401, "UNAUTHORIZED"))?;
        let user = row.get::<String>(0)?;
        let active = row.get::<Option<String>>(1)?;
        let org = active.ok_or(err(400, "NO_ACTIVE_ORGANIZATION"))?;
        let denied = err(403, "YOU_ARE_NOT_ALLOWED_TO_ACCESS_THIS_ORGANIZATION");
        if b.get("organizationId").is_some_and(|v| v != &org) {
            return Err(denied);
        }
        if let Some(slug) = b.get("organizationSlug") {
            let rows = org::list(adapter, db, &user).await?;
            if !rows
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v["id"] == org && v["slug"] == *slug)
            {
                return Err(err(400, "ORGANIZATION_NOT_FOUND"));
            }
        }
        let role = adapter
            .query(db, Operation::Org(Op::Role(&user, &org)))
            .await?
            .next()
            .await?
            .ok_or(denied)?
            .get(0)?;
        Ok(Actor { user, org, role })
    }
    pub(super) async fn dispatch(
        self,
        adapter: Adapter,
        db: &Connection,
        session: &str,
        path: &str,
        b: &Value,
    ) -> Result<Value> {
        let switch = path == "/organization/set-active";
        let a = self
            .actor(adapter, db, session, if switch { &Value::Null } else { b })
            .await?;
        if switch {
            return select::switch(adapter, db, &a.user, session, &a.org, self.0.teams, b).await;
        }
        match path {
            "/organization/create" => {
                lifecycle::create(adapter, db, &a.user, session, Some(&a.org), b, self.0, self.1).await
            }
            "/organization/invite-member" | "/organization/cancel-invitation"
            | "/organization/get-invitation" | "/organization/list-user-invitations"
            | "/organization/accept-invitation" | "/organization/reject-invitation" =>
                invites::route(adapter,db,&a,self.0,session,path,b).await,
            "/organization/list" => org::list(adapter, db, &a.user).await,
            "/organization/leave" => role::leave(adapter, db, &a, b, self.0.teams).await,
            "/organization/update-member-role" => role::change(adapter, db, &a, b).await,
            "/organization/get-organization"
            | "/organization/get-full-organization"
            | "/organization/list-invitations" => {
                details::read(adapter, db, &a, b, path, self.0.teams).await
            }
            "/organization/has-permission" => permission::check(&a, b, self.0.teams),
            "/organization/get-active-member" | "/organization/list-members" => {
                members::list(adapter, db, &a, path, b).await
            }
            "/organization/get-active-member-role" | "/organization/check-slug" => {
                lookups::lookup(adapter, db, &a, path, b).await
            }
            "/organization/update" | "/organization/delete" => {
                lifecycle::manage(adapter, db, &a, path, b, self.0).await
            }
            "/organization/remove-member" => org::remove(adapter, db, &a, b, self.0.teams).await,
            _ if self.0.teams && self.0.active_teams => active::route(adapter,db,session,&a,path,b,self.0).await,
            _ if self.0.teams => teams::route(adapter, db, &a, path, b,self.0).await,
            _ => Err(err(404, "NOT_FOUND")),
        }
    }
}

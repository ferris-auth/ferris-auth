use super::*;
impl Organization {
    pub(super) async fn dispatch(
        self,
        adapter: Adapter,
        db: &Connection,
        session: &str,
        path: &str,
        b: &Value,
    ) -> Result<Value> {
        let row = adapter
            .query(db, Operation::Org(Op::Actor(session, now())))
            .await?
            .next()
            .await?
            .ok_or(err(401, "UNAUTHORIZED"))?;
        let user = row.get::<String>(0)?;
        let active = row.get::<Option<String>>(1)?;
        if path == "/organization/create" || path == "/organization/list" {
            return org::start(adapter, db, session, &user, path, b).await;
        }
        let org = active.ok_or(err(400, "NO_ACTIVE_ORGANIZATION"))?;
        if path == "/organization/set-active" {
            return select::switch(adapter, db, &user, session, &org, self.teams, b).await;
        }
        let denied = err(403, "YOU_ARE_NOT_ALLOWED_TO_ACCESS_THIS_ORGANIZATION");
        if b.get("organizationId").is_some_and(|v| v != &org) {
            return Err(denied);
        }
        if let Some(slug) = b.get("organizationSlug") {
            let rows = org::start(adapter, db, session, &user, "/organization/list", b).await?;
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
        let a = Actor { user, org, role };
        match path {
            "/organization/leave" => role::leave(adapter,db,&a,b,self.teams).await,
            "/organization/update-member-role" => role::change(adapter,db,&a,b).await,
            "/organization/get-organization" | "/organization/get-full-organization"
            | "/organization/list-invitations" => details::read(adapter, db, &a, b, path, self.teams).await,
            "/organization/has-permission" => permission::check(&a, b, self.teams),
            "/organization/get-active-member" | "/organization/list-members" => {
                members::list(adapter, db, &a, path, b).await
            }
            "/organization/get-active-member-role" => {
                let id = if b.get("userId").is_some() {
                    input(b, "userId")?
                } else {
                    &a.user
                };
                let role = adapter
                    .query(db, Operation::Org(Op::Role(id, &a.org)))
                    .await?
                    .next()
                    .await?
                    .ok_or(err(403, "YOU_ARE_NOT_A_MEMBER_OF_THIS_ORGANIZATION"))?
                    .get::<String>(0)?;
                Ok(json!({"role": role}))
            }
            "/organization/check-slug" => {
                let slug = input(b, "slug")?;
                if adapter
                    .query(db, Operation::Org(Op::Slug(slug)))
                    .await?
                    .next()
                    .await?
                    .is_some()
                {
                    Err(err(400, "ORGANIZATION_SLUG_ALREADY_TAKEN"))
                } else {
                    Ok(json!({"status":true}))
                }
            }
            "/organization/remove-member" => org::remove(adapter, db, &a, b, self.teams).await,
            _ if self.teams => teams::route(adapter, db, &a, path, b).await,
            _ => Err(err(404, "NOT_FOUND")),
        }
    }
}

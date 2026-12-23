use super::*;
impl Organization {
    pub(super) async fn dispatch(
        self,
        db: &Connection,
        session: &str,
        path: &str,
        b: &Value,
    ) -> Result<Value> {
        let row = db
            .query(
                "SELECT s.userId, s.activeOrganizationId FROM eligible_session s
        JOIN user u ON u.id=s.userId WHERE s.id=? AND s.expiresAt>?2 AND s.allowedFrom<=?2
        AND u.role IN ('user','admin','superadmin')",
                params![session, now()],
            )
            .await?
            .next()
            .await?
            .ok_or(err(401, "UNAUTHORIZED"))?;
        let user = row.get::<String>(0)?;
        let active = row.get::<Option<String>>(1)?;
        if path == "/organization/create" || path == "/organization/list" {
            return org::start(db, session, &user, path, b).await;
        }
        let org = active.ok_or(err(400, "NO_ACTIVE_ORGANIZATION"))?;
        let denied = err(403, "YOU_ARE_NOT_ALLOWED_TO_ACCESS_THIS_ORGANIZATION");
        if b.get("organizationId").is_some_and(|v| v != &org) {
            return Err(denied);
        }
        let role = db
            .query(
                "SELECT role FROM member WHERE userId=? AND organizationId=?",
                params![user.clone(), org.clone()],
            )
            .await?
            .next()
            .await?
            .ok_or(denied)?
            .get(0)?;
        let a = Actor { user, org, role };
        match path {
            "/organization/get-active-member" | "/organization/list-members" => {
                members::list(db, &a, path).await
            }
            "/organization/set-active" => members::select(db, &a, b).await,
            "/organization/remove-member" => org::remove(db, &a, b, self.teams).await,
            _ if self.teams => teams::route(db, &a, path, b).await,
            _ => Err(err(404, "NOT_FOUND")),
        }
    }
}

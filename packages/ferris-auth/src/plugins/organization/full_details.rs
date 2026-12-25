use super::*;

fn target(body: &Value) -> Result<Option<(&str, &str)>> {
    for (key, field) in [("organizationSlug", "slug"), ("organizationId", "id")] {
        if let Some(value) = body.get(key) {
            let value = value.as_str().ok_or(err(400, "VALIDATION_ERROR"))?;
            if !value.is_empty() {
                return Ok(Some((field, input(body, key)?)));
            }
        }
    }
    Ok(None)
}

impl Configured {
    pub(super) async fn full_details(
        self,
        adapter: Adapter,
        db: &Connection,
        session: &str,
        body: &Value,
    ) -> Result<Value> {
        // Start with a current human session and its existing eligibility check.
        let mut actor = self.actor(adapter, db, session, &Value::Null).await?;
        let Some((field, value)) = target(body)? else {
            return details::read(
                adapter,
                db,
                &actor,
                body,
                "/organization/get-full-organization",
                self.0.teams,
            )
            .await;
        };
        let denied = || err(403, "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION");
        let organizations = org::list(adapter, db, &actor.user).await?;
        let row = organizations
            .as_array()
            .and_then(|list| list.iter().find(|row| row[field] == value))
            .cloned()
            .ok_or_else(denied)?;
        actor.org = input(&row, "id")?.to_owned();
        actor.role = adapter
            .query(db, Operation::Org(Op::Role(&actor.user, &actor.org)))
            .await?
            .next()
            .await?
            .ok_or_else(denied)?
            .get(0)?;
        // Projection uses only the target-scoped actor. This read never changes a session.
        details::full(adapter, db, &actor, body, self.0.teams, row).await
    }
}

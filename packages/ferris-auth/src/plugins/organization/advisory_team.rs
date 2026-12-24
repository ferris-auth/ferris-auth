use super::*;

pub(crate) async fn team_hint(
    adapter: Adapter,
    db: &Connection,
    session: &str,
    user: &str,
    organization: &str,
) -> libsql::Result<Option<String>> {
    let query = Change::TeamHint(session, user, organization, now());
    let row = adapter
        .query(db, Operation::Org(Op::Lifecycle(query)))
        .await?
        .next()
        .await?;
    row.map(|row| row.get(0)).transpose()
}

impl Configured {
    pub(crate) async fn advisory_team_with(
        self,
        adapter: Adapter,
        db: &Connection,
        session: &str,
        path: &str,
        body: Value,
    ) -> Result<Value> {
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await?;
        let response = self
            .with_team_default(adapter, &tx, session, path, body)
            .await;
        if response.is_ok() {
            tx.commit().await?;
        } else {
            tx.rollback().await?;
        }
        response
    }

    async fn with_team_default(
        self,
        adapter: Adapter,
        db: &Connection,
        session: &str,
        path: &str,
        mut body: Value,
    ) -> Result<Value> {
        if body.get("teamId").is_none() {
            let actor = self.actor(adapter, db, session, &body).await?;
            if let Some(team) = team_hint(adapter, db, session, &actor.user, &actor.org).await? {
                body["teamId"] = json!(team);
            }
        }
        // The same dispatcher still resolves team ownership and a current seat.
        let result = self.dispatch(adapter, db, session, path, &body).await?;
        if path == "/organization/set-active-team" {
            let clear = Change::ClearTeamHint(session);
            adapter
                .execute(db, Operation::Org(Op::Lifecycle(clear)))
                .await?;
        }
        Ok(result)
    }
}

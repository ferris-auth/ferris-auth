use super::*;
impl Organization {
    pub async fn call(self, db: &impl Source, session_id: &str, path: &str, body: Value) -> Result<Value> {
        self.call_with(Adapter::default(), db, session_id, path, body)
            .await
    }
    pub async fn call_with(
        self,
        adapter: Adapter,
        db: &impl Source,
        session_id: &str,
        path: &str,
        body: Value,
    ) -> Result<Value> {
        Self::configured(OrganizationOptions {
            teams: self.teams,
            ..Default::default()
        })
        .call_with(adapter, db, session_id, path, body)
        .await
    }
    pub fn configured(options: OrganizationOptions) -> Configured {
        Configured(options, TeamDates::Legacy)
    }
    pub async fn provision(self, db: &impl Source, owner: &str, name: &str, slug: &str) -> Result<Value> {
        self.provision_with(Adapter::default(), db, owner, name, slug)
            .await
    }
    pub async fn provision_with(
        self,
        adapter: Adapter,
        db: &impl Source,
        owner: &str,
        name: &str,
        slug: &str,
    ) -> Result<Value> {
        provision::provision(adapter, &db.auth_connection(), owner, name, slug, self.teams).await
    }
}

impl Configured {
    pub(crate) fn team_dates(self, dates: TeamDates) -> Self {
        Self(self.0, dates)
    }
    pub async fn call_with(
        self,
        adapter: Adapter,
        db: &impl Source,
        session_id: &str,
        path: &str,
        body: Value,
    ) -> Result<Value> {
        self.request(adapter, db, session_id, path, body, false).await
    }

    pub(crate) async fn full_details_with(
        self,
        adapter: Adapter,
        db: &impl Source,
        session_id: &str,
        body: Value,
    ) -> Result<Value> {
        self.request(adapter, db, session_id, "/organization/get-full-organization", body, true)
            .await
    }

    pub(crate) async fn select_with(
        self,
        adapter: Adapter,
        db: &impl Source,
        session_id: &str,
        body: Value,
    ) -> Result<Value> {
        self.request(adapter, db, session_id, "/organization/set-active", body, true)
            .await
    }

    async fn request(
        self,
        adapter: Adapter,
        db: &impl Source,
        session_id: &str,
        path: &str,
        body: Value,
        standalone: bool,
    ) -> Result<Value> {
        let tx = db
            .auth_connection()
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await?;
        let result = match (standalone, path) {
            (true, "/organization/get-full-organization") => {
                self.full_details(adapter, &tx, session_id, &body).await
            }
            (true, "/organization/set-active") => {
                self.select_standalone(adapter, &tx, session_id, &body).await
            }
            _ => self.dispatch(adapter, &tx, session_id, path, &body).await,
        };
        if result.is_ok() {
            tx.commit().await?;
        } else {
            tx.rollback().await?;
        }
        result
    }
}

use super::*;
impl Builder {
    /// Build the standalone router and its server-only API.
    pub async fn build_with_api(
        self,
        db: Arc<Database>,
        c: Config,
    ) -> io::Result<(Router, crate::ServerApi)> {
        self.validate(&c)?;
        let protocol = self.protocol(crate::storage::local(db.clone()), &c.origin)?;
        let keys = self.key_sessions();
        let p = self.0;
        let (app, api) =
            auth::server::standalone(crate::storage::local(db.clone()), c, p.clone(), self.1)?;
        let dates = auth::schema::install(&db, &p, self.1).await?;
        Ok((
            app.layer(axum::Extension(dates))
                .layer(axum::Extension(keys))
                .merge(protocol),
            api,
        ))
    }
    /// Build the unchanged managed router and its server-only API.
    pub async fn managed_with_api(
        self,
        db: Arc<Database>,
        c: Config,
        factor_context: &'static str,
        identity_policy: crate::HostIdentity,
    ) -> io::Result<(Router, crate::ServerApi)> {
        let keys = self.key_sessions();
        let p = self.0;
        if keys.is_some()
            || p.has("jwt")
            || p.active_teams()
            || p.stores_last_login()
            || !auth::schema::plan::strict(&p)
            || factor_context.is_empty()
            || p.has("two-factor") != c.factor_keyring.is_some()
        {
            return Err(io::Error::other("Invalid host-managed identity profile"));
        }
        let db = crate::storage::local(db);
        auth::managed::validate(&db, self.1).await?;
        auth::managed::routes(db, c, p, factor_context, identity_policy, self.1)
    }
}

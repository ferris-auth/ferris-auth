use super::*;

impl crate::Builder {
    /// Install or reopen only the native, full interactive SQLite profile.
    /// An existing schema with another fingerprint is never converted.
    pub async fn build_native_sqlite(
        self,
        db: std::sync::Arc<Database>,
        config: crate::Config,
    ) -> io::Result<axum::Router> {
        self.build_native_profile(db, config, false).await
    }

    /// Allow standalone organization selection to be cleared on a fresh install.
    /// Pre-existing schemas keep the capabilities of their recorded marker.
    pub async fn build_native_sqlite_allow_unselected(
        self,
        db: std::sync::Arc<Database>,
        config: crate::Config,
    ) -> io::Result<axum::Router> {
        self.build_native_profile(db, config, true).await
    }

    async fn build_native_profile(
        self,
        db: std::sync::Arc<Database>,
        config: crate::Config,
        unselected: bool,
    ) -> io::Result<axum::Router> {
        self.validate(&config)?;
        let protocol = self.protocol(crate::storage::local(db.clone()), &config.origin)?;
        let (p, adapter) = self.into_parts();
        if !plan::strict(&p)
            || !p.teams()
            || !["two-factor", "passkey", "api-key"]
                .iter()
                .all(|id| p.has(id))
        {
            return Err(io::Error::other(
                "Native SQLite requires the full interactive profile",
            ));
        }
        let sql = standalone_batches(&p, true);
        let legacy = standalone_batches(&p, false);
        let (mut versions, mut sql) = super::sqlite_plan(sql, &legacy, p.has("api-key"));
        if unselected {
            versions.append_unselected(&mut sql, unselected::guards());
        }
        let router = crate::auth::router(crate::storage::local(db.clone()), config, p, adapter)?;
        let dates = super::install_batches(&db, sql, versions, adapter, None).await?;
        Ok(router.layer(axum::Extension(dates)).merge(protocol))
    }
}

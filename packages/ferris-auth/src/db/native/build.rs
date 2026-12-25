use super::*;

#[derive(Clone, Copy)]
enum Selection {
    Strict,
    Nullable,
    AdvisoryTeam,
}

impl crate::Builder {
    /// Install or reopen only the native, full interactive SQLite profile.
    /// An existing schema with another fingerprint is never converted.
    pub async fn build_native_sqlite(
        self,
        db: std::sync::Arc<Database>,
        config: crate::Config,
    ) -> io::Result<axum::Router> {
        self.build_native_profile(db, config, Selection::Strict)
            .await
    }

    /// Allow standalone organization selection to be cleared on a fresh install.
    /// Pre-existing schemas keep the capabilities of their recorded marker.
    pub async fn build_native_sqlite_allow_unselected(
        self,
        db: std::sync::Arc<Database>,
        config: crate::Config,
    ) -> io::Result<axum::Router> {
        self.build_native_profile(db, config, Selection::Nullable)
            .await
    }

    /// Install the opt-in standalone profile with nullable organization selection
    /// and a display-only team hint after removal. Requires active Teams.
    pub async fn build_native_sqlite_advisory_team(
        self,
        db: std::sync::Arc<Database>,
        config: crate::Config,
    ) -> io::Result<axum::Router> {
        self.build_native_profile(db, config, Selection::AdvisoryTeam)
            .await
    }

    async fn build_native_profile(
        self,
        db: std::sync::Arc<Database>,
        config: crate::Config,
        selection: Selection,
    ) -> io::Result<axum::Router> {
        self.validate(&config)?;
        let protocol = self.protocol(crate::storage::local(db.clone()), &config.origin)?;
        let keys = self.key_sessions();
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
        if !matches!(selection, Selection::Strict) {
            versions.append_unselected(&mut sql, unselected::guards());
        }
        if matches!(selection, Selection::AdvisoryTeam) {
            if !p.active_teams() {
                return Err(io::Error::other("Advisory selection requires active Teams"));
            }
            versions.append_advisory_team(&mut sql, include_str!("advisory-team.sql").into());
        }
        let router = crate::auth::router(crate::storage::local(db.clone()), config, p, adapter)?;
        let dates = super::install_batches(&db, sql, versions, adapter, None).await?;
        Ok(router.layer(axum::Extension(dates)).layer(axum::Extension(keys)).merge(protocol))
    }
}

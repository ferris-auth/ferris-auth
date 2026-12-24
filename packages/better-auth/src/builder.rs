use super::{Config, auth};
use auth_core::{Plugin, Registry};
use axum::Router;
use libsql::Database;
use std::{io, sync::Arc};

#[derive(Default)]
pub struct Builder(Registry, crate::adapters::Adapter);
impl Builder {
    pub fn adapter(mut self, adapter: impl Into<crate::adapters::Adapter>) -> Self {
        self.1 = adapter.into();
        self
    }
    pub fn adapter_name(&self) -> &'static str {
        self.1.name()
    }
}

impl Builder {
    pub fn plugin(mut self, p: Plugin) -> io::Result<Self> {
        self.0.register(p)?;
        Ok(self)
    }
    pub fn plugins(&self) -> &Registry {
        &self.0
    }
    pub async fn build(self, db: Arc<Database>, c: Config) -> io::Result<Router> {
        let p = self.0;
        let strict = auth::schema::plan::strict(&p);
        if !strict
            && p.ids()
                .any(|id| !matches!(id, "organization" | "last-login-method"))
        {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Interactive profile requires username, admin and organization",
            ));
        }
        if p.has("two-factor") != c.factor_keyring.is_some() {
            return Err(io::Error::other(
                "Supply a keyring exactly when enabling two-factor",
            ));
        }
        let app = auth::router(db.clone(), c, p.clone(), self.1)?;
        auth::schema::install(&db, &p, self.1).await?;
        Ok(app)
    }
}

impl Builder {
    /// Relative identity routes for a host with verified membership and session
    /// views. The host owns schema integrity, bootstrap, keys and team operations.
    /// Use the same stable factor context as the host's encrypted records.
    pub async fn managed_routes(
        self,
        db: Arc<Database>,
        c: Config,
        factor_context: &'static str,
    ) -> io::Result<Router> {
        let p = self.0;
        if !auth::schema::plan::strict(&p)
            || factor_context.is_empty()
            || p.has("two-factor") != c.factor_keyring.is_some()
        {
            return Err(io::Error::other("Invalid host-managed identity profile"));
        }
        auth::managed::validate(&db, self.1).await?;
        auth::managed::routes(db, c, p, factor_context, self.1)
    }
}

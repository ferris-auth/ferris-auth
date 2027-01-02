mod server;
use super::{Config, auth};
mod key_sessions;
use auth_core::{Plugin, Registry};
use axum::Router;
use libsql::Database;
use std::{io, sync::Arc};

#[derive(Default)]
pub struct Builder(
    Registry,
    crate::adapters::Adapter,
    #[cfg(feature = "sea-orm")] pub(crate) Option<crate::provider::Service>,
    Option<crate::ApiKeyRequestSessions>,
);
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
    pub(crate) fn into_parts(self) -> (Registry, crate::adapters::Adapter) {
        (self.0, self.1)
    }
    pub(crate) fn validate(&self, c: &Config) -> io::Result<()> {
        crate::auth::key_session::validate(self.key_sessions(), &self.0)?;
        let p = &self.0;
        let strict = auth::schema::plan::strict(&p);
        if p.stores_last_login() && !strict {
            return Err(io::Error::other("Last login storage requires the interactive profile"));
        }
        if p.active_teams() && (!strict || !p.teams()){
            return Err(io::Error::other("Active team selection requires the standalone Teams profile"));
        }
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
        Ok(())
    }
    pub async fn build(self, db: Arc<Database>, c: Config) -> io::Result<Router> {
        self.build_with_api(db, c).await.map(|v| v.0)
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
        identity_policy: crate::HostIdentity,
    ) -> io::Result<Router> {
        self.managed_with_api(db, c, factor_context, identity_policy).await.map(|v| v.0)
    }
}

#[cfg(not(feature = "sea-orm"))]
impl Builder {
    pub(crate) fn protocol(&self, _: Arc<crate::storage::Database>, _: &str) -> io::Result<Router> {
        if self.0.has("jwt") {
            return Err(io::ErrorKind::Unsupported.into());
        }
        Ok(Router::new())
    }
}

use super::{Config, auth};
use auth_core::{Plugin, Registry};
use axum::Router;
use libsql::Database;
use std::{io, sync::Arc};

#[derive(Default)]
pub struct Builder(Registry);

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
        let app = auth::router(db.clone(), c, p.clone())?;
        auth::schema::install(&db, &p).await?;
        Ok(app)
    }
}

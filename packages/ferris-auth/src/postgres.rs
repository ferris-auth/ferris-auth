//! Dedicated, server-configured pool. The router never accepts a browser-supplied DSN.
use crate::{Builder, Config, adapters::Adapter, auth, storage::Database};
use sea_orm::{ConnectOptions, DatabaseConnection};
use std::{io, sync::Arc};

pub struct Postgres {
    db: DatabaseConnection,
    source: Arc<Database>,
}
impl Postgres {
    /// Use a private local socket or require verified TLS for network connections.
    pub async fn connect(url: &str, max_connections: u32) -> io::Result<Self> {
        let failed = || io::Error::other("Cannot connect to authentication database");
        if max_connections == 0
            || !(url.starts_with("postgres://") || url.starts_with("postgresql://"))
        {
            return Err(failed());
        }
        let mut options = ConnectOptions::new(url);
        options
            .max_connections(max_connections)
            .set_schema_search_path("public,pg_temp")
            .sqlx_logging(false)
            .record_stmt_in_spans(false);
        let db = sea_orm::Database::connect(options)
            .await
            .map_err(|_| failed())?;
        let source = Arc::new(Database::postgres(db.clone()).map_err(|_| failed())?);
        Ok(Self { db, source })
    }
    pub fn connection(&self) -> libsql::Result<auth_core::transport::Connection> {
        self.source.connect()
    }
    /// Run once, explicitly, after installing an interactive profile.
    pub async fn bootstrap(&self, username: &str, email: &str, password: &str) -> io::Result<()> {
        let c = self.connection().map_err(io::Error::other)?;
        auth::admin::bootstrap_postgres(&c, username, email, password).await
    }
}

impl Builder {
    pub async fn build_postgres(self, db: &Postgres, c: Config) -> io::Result<axum::Router> {
        self.validate(&c)?;
        let protocol = self.protocol(db.source.clone(), &c.origin)?;
        let keys = self.key_sessions();
        let (p, adapter) = self.into_parts();
        if !matches!(adapter, Adapter::SeaOrm(_)) {
            return Err(io::Error::other("PostgreSQL requires the SeaORM adapter"));
        }
        let app = auth::router(db.source.clone(), c, p.clone(), adapter)?;
        let dates = auth::schema::postgres::install(&db.db, &p).await?;
        Ok(app.layer(axum::Extension(dates)).layer(axum::Extension(keys)).merge(protocol))
    }
}

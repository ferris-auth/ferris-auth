//! Server-owned connections only. Disable SQLx logging and statement spans
//! on supplied pools. Only pass statements built by the trusted adapter.
mod pg;
mod rows;
mod transaction;
mod values;
use libsql::Result;
pub use rows::{Row, Rows};
use sea_orm::{DatabaseConnection, DatabaseConnectionType, DatabaseTransaction};
use std::sync::{Arc, atomic::AtomicBool};
pub use transaction::Transaction;
pub use values::Decode;

fn error() -> libsql::Error {
    libsql::Error::Misuse("Storage operation failed".into())
}

#[derive(Clone)]
pub struct Database(Source);
#[derive(Clone)]
enum Source {
    Local(Arc<libsql::Database>),
    Pg(DatabaseConnection),
}

impl Database {
    pub fn libsql(db: Arc<libsql::Database>) -> Self {
        Self(Source::Local(db))
    }
    pub fn postgres(db: DatabaseConnection) -> Result<Self> {
        if !matches!(
            &db.inner,
            DatabaseConnectionType::SqlxPostgresPoolConnection(_)
        ) || db.get_postgres_connection_pool().is_closed()
        {
            return Err(error());
        }
        Ok(Self(Source::Pg(db)))
    }
    pub fn connect(&self) -> Result<Connection> {
        Ok(Connection(match &self.0 {
            Source::Local(db) => Backend::Local(db.connect().map_err(|_| error())?),
            Source::Pg(db) if !db.get_postgres_connection_pool().is_closed() => {
                Backend::Pg(db.clone())
            }
            _ => return Err(error()),
        }))
    }
}

pub struct Connection(Backend);
enum Backend {
    Local(libsql::Connection),
    LocalTx(libsql::Transaction),
    Pg(DatabaseConnection),
    PgTx(DatabaseTransaction, AtomicBool),
}
impl Connection {
    pub fn libsql(c: &libsql::Connection) -> Self {
        Self(Backend::Local(c.clone()))
    }
    pub fn is_postgres(&self) -> bool {
        matches!(self.0, Backend::Pg(_) | Backend::PgTx(..))
    }
    pub fn sqlite(&self) -> Result<&libsql::Connection> {
        match &self.0 {
            Backend::Local(c) => Ok(c),
            Backend::LocalTx(tx) => Ok(tx),
            _ => self.reject(),
        }
    }
    fn reject<T>(&self) -> Result<T> {
        if let Backend::PgTx(_, failed) = &self.0 {
            failed.store(true, std::sync::atomic::Ordering::Release)
        }
        Err(error())
    }
}

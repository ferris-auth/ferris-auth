//! Accept caller-owned libSQL connections even when PostgreSQL is compiled in.
#[cfg(feature = "postgres")]
pub use auth_core::transport::{Connection, Rows};
#[cfg(not(feature = "postgres"))]
pub use libsql::{Connection, Rows};
use std::ops::Deref;

pub trait Source: Sync {
    fn auth_connection(&self) -> impl Deref<Target = Connection> + Send + Sync;
}
impl Source for Connection {
    fn auth_connection(&self) -> impl Deref<Target = Connection> + Send + Sync {
        self
    }
}
impl Source for libsql::Transaction {
    fn auth_connection(&self) -> impl Deref<Target = Connection> + Send + Sync {
        (**self).auth_connection()
    }
}
#[cfg(feature = "postgres")]
impl Source for libsql::Connection {
    fn auth_connection(&self) -> impl Deref<Target = Connection> + Send + Sync {
        Box::new(Connection::libsql(self))
    }
}
#[cfg(feature = "postgres")]
impl Source for auth_core::transport::Transaction {
    fn auth_connection(&self) -> impl Deref<Target = Connection> + Send + Sync {
        &**self
    }
}

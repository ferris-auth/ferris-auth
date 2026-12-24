pub use auth_api_key::connection::{Connection, Rows, Source};
#[cfg(feature = "postgres")]
pub use auth_core::transport::{Database, Row, Transaction};
#[cfg(not(feature = "postgres"))]
pub use libsql::{Database, Row, Transaction};
use std::sync::Arc;

pub(crate) fn local(db: Arc<libsql::Database>) -> Arc<Database> {
    #[cfg(feature = "postgres")]
    return Arc::new(Database::libsql(db));
    #[cfg(not(feature = "postgres"))]
    db
}

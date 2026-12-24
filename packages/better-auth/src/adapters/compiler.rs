use super::{Adapter, Operation};
use auth_core::storage::keys::Op;
use libsql::{Result, Value};

#[derive(Clone, Copy)]
pub(super) struct Keys(pub Adapter);
impl auth_api_key::Compiler for Keys {
    fn libsql(self, op: Op<'_>) -> Result<(String, Vec<Value>)> {
        self.0.parts(Operation::Keys(op))
    }
    #[cfg(feature = "postgres")]
    fn postgres(self, op: Op<'_>) -> Result<sea_orm::Statement> {
        self.0.postgres(Operation::Keys(op))
    }
}
#[cfg(feature = "postgres")]
impl Adapter {
    pub(super) fn postgres(self, op: Operation<'_>) -> Result<sea_orm::Statement> {
        match self {
            Self::SeaOrm(a) => Ok(a.statement(sea_orm::DbBackend::Postgres, op)),
            Self::LibSql => Err(libsql::Error::Misuse("PostgreSQL adapter required".into())),
        }
    }
}

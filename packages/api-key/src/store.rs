use crate::connection::{Connection, Rows};
use auth_core::storage::keys::Op;
use libsql::{Result, Value};
type Plan = Result<(String, Vec<Value>)>;
pub trait Compiler: Copy + Send + Sync {
    fn libsql(self, op: Op<'_>) -> Plan;
    #[cfg(feature = "postgres")]
    fn postgres(self, _: Op<'_>) -> Result<sea_orm::Statement> {
        Err(libsql::Error::Misuse("PostgreSQL adapter required".into()))
    }
}
impl<F> Compiler for F
where
    F: for<'a> Fn(Op<'a>) -> Plan + Copy + Send + Sync,
{
    fn libsql(self, op: Op<'_>) -> Plan {
        self(op)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Store<'a, F>(pub &'a Connection, pub F);
impl<F: Compiler> Store<'_, F> {
    pub async fn query(self, op: Op<'_>) -> Result<Rows> {
        #[cfg(feature = "postgres")]
        if self.0.is_postgres() {
            return self.0.query_pg(self.1.postgres(op)?).await;
        }
        let (sql, args) = self.1.libsql(op)?;
        #[cfg(feature = "postgres")]
        return self.0.sqlite()?.query(&sql, args).await.map(Rows::libsql);
        #[cfg(not(feature = "postgres"))]
        self.0.query(&sql, args).await
    }
    pub async fn execute(self, op: Op<'_>) -> Result<u64> {
        #[cfg(feature = "postgres")]
        if self.0.is_postgres() {
            return self.0.execute_pg(self.1.postgres(op)?).await;
        }
        let (sql, args) = self.1.libsql(op)?;
        #[cfg(feature = "postgres")]
        return self.0.sqlite()?.execute(&sql, args).await;
        #[cfg(not(feature = "postgres"))]
        self.0.execute(&sql, args).await
    }
}

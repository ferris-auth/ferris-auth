// Keep the caller's selected compiler on the transaction connection.
use auth_core::storage::keys::Op;
use libsql::{Connection, Result, Rows, Value};

type Plan = Result<(String, Vec<Value>)>;
pub trait Compiler: for<'a> Fn(Op<'a>) -> Plan + Copy + Send + Sync {}
impl<F> Compiler for F where F: for<'a> Fn(Op<'a>) -> Plan + Copy + Send + Sync {}

#[derive(Clone, Copy)]
pub(super) struct Store<'a, F>(pub &'a Connection, pub F);
impl<F: Compiler> Store<'_, F> {
    pub async fn query(self, op: Op<'_>) -> Result<Rows> {
        let (sql, args) = (self.1)(op)?;
        self.0.query(&sql, args).await
    }
    pub async fn execute(self, op: Op<'_>) -> Result<u64> {
        let (sql, args) = (self.1)(op)?;
        self.0.execute(&sql, args).await
    }
}

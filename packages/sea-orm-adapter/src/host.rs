//! Host-specific policy queries can share the libSQL binder and transaction.
//! Accept built statements through SeaORM's typed builders only.
use super::{SeaOrmAdapter, bind};
use libsql::{Connection, Result, Rows};
use sea_orm::{DbBackend, StatementBuilder};

impl SeaOrmAdapter {
    pub async fn read<S: StatementBuilder>(self, db: &Connection, plan: &S) -> Result<Rows> {
        let (sql, values) = bind::parts(DbBackend::Sqlite.build(plan))?;
        db.query(&sql, values).await
    }
    pub async fn write<S: StatementBuilder>(self, db: &Connection, plan: &S) -> Result<u64> {
        let (sql, values) = bind::parts(DbBackend::Sqlite.build(plan))?;
        db.execute(&sql, values).await
    }
}

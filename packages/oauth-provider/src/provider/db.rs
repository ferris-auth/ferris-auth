use super::*;
use crate::storage::{Row, Rows};
use auth_sea_orm::{SeaOrmAdapter, StatementBuilder};

pub(super) async fn read<S: StatementBuilder>(c: &Connection, q: &S) -> libsql::Result<Rows> {
    #[cfg(feature = "postgres")]
    if c.is_postgres() {
        return c.query_pg(sea_orm::DbBackend::Postgres.build(q)).await;
    }
    #[cfg(feature = "postgres")]
    return SeaOrmAdapter.read(c.sqlite()?, q).await.map(Rows::libsql);
    #[cfg(not(feature = "postgres"))]
    SeaOrmAdapter.read(c, q).await
}
pub async fn one<S: StatementBuilder>(c: &Connection, q: &S) -> Result<Row> {
    let mut rows = read(c, q).await?;
    let row = rows.next().await?.ok_or(Denied)?;
    // All plans are keyed or join a single immutable binding.
    Ok(row)
}
pub async fn count<S: StatementBuilder>(c: &Connection, q: &S) -> Result<u64> {
    #[cfg(feature = "postgres")]
    if c.is_postgres() {
        return Ok(c.execute_pg(sea_orm::DbBackend::Postgres.build(q)).await?);
    }
    #[cfg(feature = "postgres")]
    let c = c.sqlite()?;
    Ok(SeaOrmAdapter.write(c, q).await?)
}
pub async fn write<S: StatementBuilder>(c: &Connection, q: &S) -> Result<()> {
    ensure(count(c, q).await? == 1)
}
/// A remote transaction's Drop only *schedules* rollback. Finish it before
/// replying, so the next request cannot race a rejected request's write lock.
pub async fn run<T>(c: &Connection, op: impl AsyncFnOnce(&Connection) -> Result<T>) -> Result<T> {
    let tx = c
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await?;
    match op(&tx).await {
        Ok(value) => {
            tx.commit().await?;
            Ok(value)
        }
        Err(error) => {
            tx.rollback().await?;
            Err(error)
        }
    }
}

//! Add as a child module of the SeaORM adapter. The caller owns the transaction.
use crate::SeaOrmAdapter;
use auth_core::storage::Operation;
use sea_orm::{ConnectionTrait, DbErr, QueryResult};

/// Use only for a unique predicate or an explicitly ordered single-row plan.
/// SeaORM query_one_raw returns the first row. It cannot detect ambiguity.
pub async fn first<C: ConnectionTrait>(
    db: &C,
    op: Operation<'_>,
) -> Result<Option<QueryResult>, DbErr> {
    let stmt = SeaOrmAdapter.statement(db.get_database_backend(), op);
    db.query_one_raw(stmt).await
}

pub async fn all<C: ConnectionTrait>(db: &C, op: Operation<'_>) -> Result<Vec<QueryResult>, DbErr> {
    let stmt = SeaOrmAdapter.statement(db.get_database_backend(), op);
    db.query_all_raw(stmt).await
}

/// Preserve the library's fail-closed identity lookup semantics.
/// The operation must bound its result set, e.g. LIMIT 2 for ambiguous identity.
pub async fn unique<C: ConnectionTrait>(
    db: &C,
    op: Operation<'_>,
) -> Result<Option<QueryResult>, DbErr> {
    let mut rows = all(db, op).await?;
    if rows.len() > 1 {
        return Err(DbErr::Custom("Ambiguous identity".to_owned()));
    }
    Ok(rows.pop())
}

/// Return the affected count so the owning policy can require exactly one.
pub async fn execute<C: ConnectionTrait>(db: &C, op: Operation<'_>) -> Result<u64, DbErr> {
    let stmt = SeaOrmAdapter.statement(db.get_database_backend(), op);
    Ok(db.execute_raw(stmt).await?.rows_affected())
}

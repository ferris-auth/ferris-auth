//! Install into a dedicated PostgreSQL database, in one transaction.
mod plan;
use crate::adapters::SeaOrmAdapter;
use auth_core::{
    Registry,
    storage::{Operation::System, system::Op},
};
use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbBackend, DbErr, IsolationLevel, TransactionTrait,
    sea_query::{Expr, ExprTrait, Query},
};
use sha2::{Digest, Sha256};
use std::io;

pub(crate) async fn install(db: &DatabaseConnection, p: &Registry) -> io::Result<()> {
    let failed = |_: DbErr| io::Error::other("Cannot initialize or verify authentication schema");
    let tx = db
        .begin_with_config(Some(IsolationLevel::Serializable), None)
        .await
        .map_err(failed)?;
    if let Err(e) = check(&tx, p).await {
        tx.rollback().await.map_err(failed)?;
        return Err(failed(e));
    }
    tx.commit().await.map_err(failed)
}

async fn check(tx: &sea_orm::DatabaseTransaction, p: &Registry) -> Result<(), DbErr> {
    let batches = plan::batches(p);
    let marker = format!("{:x}", Sha256::digest(batches.join("\n")));
    let pg = DbBackend::Postgres;
    let catalog = Query::select()
        .column("relname")
        .from(("pg_catalog", "pg_class"))
        .and_where(
            Expr::col("relnamespace").in_subquery(
                Query::select()
                    .column("oid")
                    .from(("pg_catalog", "pg_namespace"))
                    .and_where(Expr::col("nspname").eq("public"))
                    .to_owned(),
            ),
        )
        .limit(1)
        .to_owned();
    if tx.query_one_raw(pg.build(&catalog)).await?.is_none() {
        for ddl in batches {
            tx.execute_unprepared(&ddl).await?;
        }
        tx.execute_unprepared("CREATE TABLE auth_schema(version TEXT PRIMARY KEY NOT NULL)")
            .await?;
        tx.execute_raw(SeaOrmAdapter.statement(pg, System(Op::SaveMarker(&marker))))
            .await?;
    }
    let find = SeaOrmAdapter.statement(pg, System(Op::Marker(&marker)));
    if tx.query_one_raw(find).await?.is_none() {
        return Err(DbErr::Custom("Incompatible plugin schema".into()));
    }
    Ok(())
}

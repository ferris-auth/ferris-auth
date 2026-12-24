//! Install into a dedicated PostgreSQL database, in one transaction.
mod plan;
use crate::adapters::SeaOrmAdapter;
use super::team_dates::{self, SchemaVersions, StandaloneSchema};
use auth_core::{
    Registry,
    storage::{Operation::System, system::Op},
};
use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbBackend, DbErr, IsolationLevel, TransactionTrait,
    sea_query::{Expr, ExprTrait, Query},
};
use std::io;

pub(crate) async fn install(db: &DatabaseConnection, p: &Registry) -> io::Result<StandaloneSchema> {
    let failed = |_: DbErr| io::Error::other("Cannot initialize or verify authentication schema");
    let tx = db
        .begin_with_config(Some(IsolationLevel::Serializable), None)
        .await
        .map_err(failed)?;
    match check(&tx, p).await {
        Ok(dates) => {
            tx.commit().await.map_err(failed)?;
            Ok(dates)
        }
        Err(error) => {
            tx.rollback().await.map_err(failed)?;
            Err(failed(error))
        }
    }
}

async fn check(tx: &sea_orm::DatabaseTransaction, p: &Registry) -> Result<StandaloneSchema, DbErr> {
    let legacy = plan::batches(p);
    let batches = team_dates::nullable_postgres(&legacy);
    let extension = p.has("api-key").then_some(auth_api_key::provenance::POSTGRES)
        .into_iter().flat_map(|ddl| ddl.split("\n-- next\n").map(str::to_owned));
    let (versions, batches) = SchemaVersions::install_plan(batches, &legacy, extension);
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
        tx.execute_raw(SeaOrmAdapter.statement(pg, System(Op::SaveMarker(&versions.fresh))))
            .await?;
    }
    let rows = tx
        .query_all_raw(SeaOrmAdapter.statement(pg, System(Op::ReadMarkers)))
        .await?;
    let [marker] = rows.as_slice() else {
        return Err(DbErr::Custom(team_dates::unknown().to_string()));
    };
    versions
        .capability(&marker.try_get::<String>("", "version")?)
        .map_err(|error| DbErr::Custom(error.to_string()))
}

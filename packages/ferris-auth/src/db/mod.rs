use crate::adapters::{Adapter, Operation::System};
use auth_core::storage::system::Op;
pub mod native;
mod team_dates;
pub(crate) use team_dates::{StandaloneSchema, TeamDates};
use team_dates::SchemaVersions;
const LAST_LOGIN_COLUMN: &str = "ALTER TABLE \"user\" ADD COLUMN \"lastLoginMethod\" text;\n";
pub(crate) mod selection;
pub(crate) mod protocol;
pub(crate) mod plan;
use crate::storage::Source;
use auth_core::Registry;
use libsql::{Database, TransactionBehavior};
use std::io;

// Pin the installed plugin set to its DDL. Never silently downgrade MFA.
pub(crate) async fn install(
    database: &Database,
    p: &Registry,
    adapter: Adapter,
) -> io::Result<StandaloneSchema> {
    let legacy = plan::batches(p);
    let fresh = team_dates::nullable_sqlite(&legacy);
    install_batches(database, fresh, legacy, adapter, plan::count_guards(p), p.has("api-key")).await
}

async fn install_batches(
    database: &Database,
    fresh: Vec<String>,
    legacy: Vec<String>,
    adapter: Adapter,
    guards: Option<String>,
    key_provenance: bool,
) -> io::Result<StandaloneSchema> {
    let extension = key_provenance.then(|| auth_api_key::provenance::SQLITE.to_owned());
    let (versions, fresh) = SchemaVersions::install_plan(fresh, &legacy, extension);
    let db = database.connect().map_err(failed)?;
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await
        .map_err(failed)?;
    let result = async {
        let dates = check(&tx, &fresh, &versions, adapter).await?;
        if let Some(guards) = guards {
            tx.execute_batch(&guards).await.map_err(failed)?;
        }
        Ok(dates)
    }
    .await;
    match result {
        Ok(dates) => {
            tx.commit().await.map_err(failed)?;
            Ok(dates)
        }
        Err(error) => {
            tx.rollback().await.map_err(failed)?;
            Err(error)
        }
    }
}
fn failed(_: libsql::Error) -> io::Error {
    io::Error::other("Cannot initialize or verify authentication schema")
}
async fn check(
    db: &libsql::Connection,
    sql: &[String],
    versions: &SchemaVersions,
    adapter: Adapter,
) -> io::Result<StandaloneSchema> {
    let empty = db
        .query(
            "SELECT 1 FROM sqlite_schema WHERE name NOT GLOB 'sqlite_*' LIMIT 1",
            (),
        )
        .await
        .map_err(failed)?
        .next()
        .await
        .map_err(failed)?
        .is_none();
    if empty {
        for batch in sql {
            db.execute_batch(batch).await.map_err(failed)?;
        }
        db.execute(
            "CREATE TABLE auth_schema(version TEXT PRIMARY KEY NOT NULL)",
            (),
        )
        .await
        .map_err(failed)?;
        adapter
            .execute(&db.auth_connection(), System(Op::SaveMarker(&versions.fresh)))
            .await
            .map_err(failed)?;
    }
    let marker = adapter
        .one(&db.auth_connection(), System(Op::ReadMarkers), |row| row.text("version"))
        .await
        .map_err(failed)?
        .ok_or_else(team_dates::unknown)?;
    versions.capability(&marker)
}

#[cfg(feature = "postgres")]
pub(crate) mod postgres;

// Keep the original lowercase hex marker, including leading zeroes.
fn schema_marker(batches: &[String]) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write;

    let mut marker = String::with_capacity(64);
    for byte in Sha256::digest(batches.join("\n")) {
        write!(marker, "{byte:02x}").expect("writing to a String");
    }
    marker
}

#[test]
fn installed_schema_marker_is_stable() {
    assert_eq!(
        schema_marker(&["a".into(), "b".into()]),
        "7e18f737311b2dc3b2f269dd78396b0351f14fb66efa879f768cb23181883c78"
    );
}

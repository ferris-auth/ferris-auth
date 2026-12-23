pub(crate) mod plan;
use auth_core::Registry;
use libsql::{Database, TransactionBehavior};
use std::io;

// Pin the installed plugin set to its DDL. Never silently downgrade MFA.
pub(crate) async fn install(database: &Database, p: &Registry) -> io::Result<()> {
    let db = database.connect().map_err(failed)?;
    let sql = plan::batches(p);
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await
        .map_err(failed)?;
    let result = check(&tx, &sql).await;
    if let Err(e) = result {
        tx.rollback().await.map_err(failed)?;
        return Err(e);
    }
    tx.commit().await.map_err(failed)
}
fn failed(_err: libsql::Error) -> io::Error {
    io::Error::other("Cannot initialize or verify authentication schema")
}
async fn check(db: &libsql::Connection, sql: &[String]) -> io::Result<()> {
    use sha2::{Digest, Sha256};
    let version = format!("{:x}", Sha256::digest(sql.join("\n")));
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
        db.execute("INSERT INTO auth_schema VALUES(?)", [version.as_str()])
            .await
            .map_err(failed)?;
    }
    if db
        .query("SELECT 1 FROM auth_schema WHERE version=?", [version])
        .await
        .map_err(failed)?
        .next()
        .await
        .map_err(failed)?
        .is_none()
    {
        return Err(io::Error::other("Incompatible plugin schema"));
    }
    Ok(())
}

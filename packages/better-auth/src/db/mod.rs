use libsql::{Connection, Database, TransactionBehavior};
use std::{io, time::Duration};
use tokio::time::timeout;

const INSTALL: &[&str] = &[
    concat!(include_str!("core.sql"), include_str!("session.sql"),),
    concat!(
        include_str!("factors.sql"),
        include_str!("../plugins/organization/models.sql"),
        include_str!("passkey.sql"),
        include_str!("../plugins/organization/teams.sql"),
    ),
    concat!(include_str!("state.sql"), include_str!("workspace.sql")),
    concat!(include_str!("guards.sql"), include_str!("identity.sql")),
];

pub async fn migrate(database: &Database) -> io::Result<()> {
    let db = database.connect().map_err(failed)?;
    timeout(Duration::from_secs(15), initialize(&db, INSTALL))
        .await
        .map_err(|_| io::Error::other("Schema check timed out"))?
}

fn failed(_: libsql::Error) -> io::Error {
    io::Error::other("Cannot initialize or verify auth schema")
}

async fn initialize(db: &Connection, batches: &[&str]) -> io::Result<()> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await
        .map_err(failed)?;
    if let Err(error) = install_or_check(&tx, batches).await {
        // Finish the remote transaction before returning to a short-lived CLI.
        tx.rollback().await.map_err(failed)?;
        return Err(error);
    }
    tx.commit().await.map_err(failed)
}

async fn install_or_check(tx: &Connection, batches: &[&str]) -> io::Result<()> {
    let empty = tx
        .query(
            "SELECT 1 FROM sqlite_master WHERE name NOT GLOB 'sqlite_*' LIMIT 1",
            (),
        )
        .await
        .map_err(failed)?
        .next()
        .await
        .map_err(failed)?
        .is_none();
    if empty {
        // execute_transactional_batch would start a nested transaction on Hrana.
        for batch in batches {
            tx.execute_batch(batch).await.map_err(failed)?;
        }
    }
    // Never repair an unknown or incomplete schema in place.
    if !installed(tx).await.unwrap_or(false) {
        return Err(io::Error::other(
            "Unsupported database. Use a dedicated empty auth database.",
        ));
    }
    Ok(())
}

async fn installed(db: &Connection) -> libsql::Result<bool> {
    let sql = "SELECT 1 FROM auth_install WHERE version='auth-v1'
        AND EXISTS(SELECT 1 FROM sqlite_master WHERE type='view' AND name='eligible_session')
        AND EXISTS(SELECT 1 FROM sqlite_master WHERE name='scope_binding' AND type='trigger')
        AND EXISTS(SELECT 1 FROM sqlite_master WHERE type='trigger' AND name='team_check')
        AND EXISTS(SELECT 1 FROM sqlite_master WHERE type='trigger' AND name='require_factor')
        AND (SELECT count(*) FROM sqlite_master WHERE type='trigger'
        AND name IN ('immutable_kind','account_owner','fixed_passkey','factor_owner','human_key'))=5
        AND EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='key_scope')";
    Ok(db.query(sql, ()).await?.next().await?.is_some())
}

use super::{credentials, now_millis, workspace};
use crate::adapters::{Adapter, Operation::System};
use crate::storage::{Connection, Source};
use auth_core::storage::system::Op;
use libsql::{Database, TransactionBehavior};
use std::io;
use uuid::Uuid;
pub(super) mod routes;
pub use routes::{AdminDefaultBanDuration, AdminDefaultBanReason, AdminDefaultRole, AdminBanPolicy, AdminReadAction, AdminReadPolicy};

async fn insert(
    adapter: Adapter,
    tx: &Connection,
    name: &str,
    email: &str,
    hash: &str,
) -> libsql::Result<bool> {
    let id = Uuid::now_v7().to_string();
    let now = now_millis();
    let user = Op::Admin {
        id: &id,
        email,
        name,
        now,
    };
    if adapter.execute(tx, System(user)).await? != 1 {
        return Ok(false);
    }
    let password = Op::Credential {
        id: &Uuid::now_v7().to_string(),
        user: &id,
        hash,
        now,
    };
    if adapter.execute(tx, System(password)).await? != 1 {
        return Ok(false);
    }
    workspace::bootstrap(adapter, tx, &id, now).await?;
    Ok(true)
}

pub(super) async fn insert_admin(
    adapter: Adapter,
    database: &Database,
    username: String,
    email: String,
    hash: String,
) -> io::Result<()> {
    let failed = |_: libsql::Error| io::Error::other("Administrator bootstrap transaction failed");
    let db = database.connect().map_err(failed)?;
    insert_on(adapter, &db.auth_connection(), username, email, hash).await
}
async fn insert_on(
    adapter: Adapter,
    db: &Connection,
    username: String,
    email: String,
    hash: String,
) -> io::Result<()> {
    let failed = |_: libsql::Error| io::Error::other("Administrator bootstrap transaction failed");
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await
        .map_err(failed)?;
    match insert(adapter, &tx, &username, &email, &hash).await {
        Ok(true) => tx.commit().await.map_err(failed),
        result => {
            tx.rollback().await.map_err(failed)?;
            result.map_err(failed)?;
            Err(io::Error::other(
                "Administrator bootstrap requires an empty user table",
            ))
        }
    }
}

pub async fn bootstrap(
    db: &Database,
    username: &str,
    email: &str,
    password: &str,
) -> io::Result<()> {
    bootstrap_with(Adapter::default(), db, username, email, password).await
}

/// Use the same adapter as the request router. Standalone installations only.
pub async fn bootstrap_with(
    adapter: impl Into<Adapter>,
    db: &Database,
    username: &str,
    email: &str,
    password: &str,
) -> io::Result<()> {
    let (user, email, hash) = prepare(username, email, password)?;
    insert_admin(adapter.into(), db, user, email, hash).await
}

#[cfg(feature = "postgres")]
pub(crate) async fn bootstrap_postgres(
    c: &Connection,
    username: &str,
    email: &str,
    password: &str,
) -> io::Result<()> {
    let (user, email, hash) = prepare(username, email, password)?;
    insert_on(crate::adapters::SeaOrmAdapter.into(), c, user, email, hash).await
}

fn prepare(username: &str, email: &str, password: &str) -> io::Result<(String, String, String)> {
    let bad = || io::Error::other("Invalid bootstrap parameters");
    let user = credentials::normalize_username(username).ok_or_else(bad)?;
    let email = credentials::normalize_email(email).ok_or_else(bad)?;
    if !credentials::valid_password(password) {
        return Err(bad());
    }
    let hash = credentials::hash_password(password)?;
    Ok((user, email, hash))
}

use super::now_millis;
use libsql::{Database, TransactionBehavior, params};
use std::io;
use uuid::Uuid;
const ADMIN_ROLE: &str = "superadmin";
pub(super) async fn insert_admin(
    database: &Database,
    username: String,
    email: String,
    hash: String,
) -> io::Result<()> {
    async fn insert(
        database: &Database,
        username: String,
        email: String,
        hash: String,
    ) -> libsql::Result<bool> {
        let connection = database.connect()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await?;
        let user_id = Uuid::now_v7().to_string();
        let now = now_millis();
        let created = transaction.execute(
            "INSERT INTO user (id, name, email, role, createdAt, updatedAt, username, displayUsername)
             SELECT ?1, 'System administrator', ?2, ?3, ?4, ?4, ?5, ?5 WHERE NOT EXISTS (SELECT 1 FROM user) AND EXISTS(SELECT 1 FROM auth_install WHERE organizationId IS NULL)",
            params![user_id.clone(), email, ADMIN_ROLE, now, username],
        ).await?;
        if created == 0 {
            transaction.rollback().await?;
            return Ok(false);
        }
        transaction.execute(
            "INSERT INTO account (id, userId, accountId, providerId, password, createdAt, updatedAt)
             VALUES (?1, ?2, ?2, 'credential', ?3, ?4, ?4)",
            params![Uuid::now_v7().to_string(), user_id.as_str(), hash, now],
        ).await?;
        if let Err(error) = super::workspace::bootstrap(&transaction, &user_id, now).await {
            transaction.rollback().await?;
            return Err(error);
        }
        transaction.commit().await?;
        Ok(true)
    }
    match insert(database, username, email, hash).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(io::Error::other(
            "Administrator bootstrap requires an empty user table",
        )),
        Err(_) => Err(io::Error::other(
            "Administrator bootstrap transaction failed",
        )),
    }
}
use super::credentials;
pub async fn bootstrap(
    db: &Database,
    username: &str,
    email: &str,
    password: &str,
) -> io::Result<()> {
    let bad = || io::Error::other("Invalid bootstrap parameters");
    let user = credentials::normalize_username(username).ok_or_else(bad)?;
    let email = credentials::normalize_email(email).ok_or_else(bad)?;
    if !credentials::valid_password(password) {
        return Err(bad());
    }
    let hash = credentials::hash_password(password)?;
    insert_admin(db, user, email, hash).await
}
pub(super) mod routes;

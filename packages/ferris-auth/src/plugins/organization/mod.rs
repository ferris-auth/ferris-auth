//! Server-only operations. Never accept a session ID directly from HTTP.
use crate::storage::{Connection, Source};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use libsql::TransactionBehavior;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;
mod dispatch;
#[path = "routes/select.rs"]
mod select;
#[path = "routes/role.rs"]
mod role;
#[path = "routes/details.rs"]
mod details;
#[path = "routes/permission.rs"]
mod permission;
#[path = "routes/page.rs"]
mod page;
#[path = "routes/manage.rs"]
mod manage;
use crate::adapters::{Adapter, Operation};
use auth_core::storage::org::Op;
#[path = "routes/members.rs"]
mod members;
#[path = "routes/org.rs"]
mod org;
#[path = "routes/provision.rs"]
mod provision;
#[path = "routes/team_change.rs"]
mod team_change;
#[path = "routes/teams.rs"]
mod teams;
#[derive(Default, Clone, Copy)]
pub struct Organization {
    pub teams: bool,
}
#[derive(Debug)]
pub struct ApiError {
    pub status: u16,
    pub code: &'static str,
}
type Result<T> = std::result::Result<T, ApiError>;
fn err(status: u16, code: &'static str) -> ApiError {
    ApiError { status, code }
}
impl From<libsql::Error> for ApiError {
    fn from(_: libsql::Error) -> Self {
        err(500, "DATABASE_ERROR")
    }
}
fn now() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}
fn id() -> String {
    Uuid::now_v7().to_string()
}
fn hash(s: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(s.as_bytes()))
}
fn input<'a>(body: &'a Value, key: &str) -> Result<&'a str> {
    body[key]
        .as_str()
        .filter(|s| !s.trim().is_empty() && s.len() <= 128)
        .ok_or(err(400, "INVALID_INPUT"))
}
struct Actor {
    user: String,
    org: String,
    role: String,
}
impl Actor {
    fn require_admin(&self, code: &'static str) -> Result<()> {
        match self.role.as_str() {
            "owner" | "admin" => Ok(()),
            _ => Err(err(403, code)),
        }
    }
}
impl Organization {
    pub async fn call(
        self,
        db: &impl Source,
        session_id: &str,
        path: &str,
        body: Value,
    ) -> Result<Value> {
        self.call_with(Adapter::default(), db, session_id, path, body)
            .await
    }
    pub async fn call_with(
        self,
        adapter: Adapter,
        db: &impl Source,
        session_id: &str,
        path: &str,
        body: Value,
    ) -> Result<Value> {
        let tx = db
            .auth_connection()
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await?;
        let result = self.dispatch(adapter, &tx, session_id, path, &body).await;
        if result.is_ok() {
            tx.commit().await?;
        } else {
            tx.rollback().await?;
        }
        result
    }
    pub async fn provision(
        self,
        db: &impl Source,
        owner: &str,
        name: &str,
        slug: &str,
    ) -> Result<Value> {
        self.provision_with(Adapter::default(), db, owner, name, slug)
            .await
    }
    pub async fn provision_with(
        self,
        adapter: Adapter,
        db: &impl Source,
        owner: &str,
        name: &str,
        slug: &str,
    ) -> Result<Value> {
        provision::provision(
            adapter,
            &db.auth_connection(),
            owner,
            name,
            slug,
            self.teams,
        )
        .await
    }
}

pub(super) fn date(t: i64) -> Result<String> {
    chrono::DateTime::from_timestamp_millis(t)
        .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .ok_or(err(500, "INVALID_DATE"))
}

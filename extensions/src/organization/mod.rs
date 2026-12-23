//! Server-only operations. Never accept a session ID directly from HTTP.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use libsql::{params, Connection, TransactionBehavior};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uuid::Uuid;
mod org;
mod provision;
mod team_change;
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
        db: &Connection,
        session_id: &str,
        path: &str,
        body: Value,
    ) -> Result<Value> {
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await?;
        let result = self.dispatch(&tx, session_id, path, &body).await;
        if result.is_ok() {
            tx.commit().await?;
        } else {
            tx.rollback().await?;
        }
        result
    }
    async fn dispatch(
        self,
        db: &Connection,
        session: &str,
        path: &str,
        b: &Value,
    ) -> Result<Value> {
        let row = db
            .query(
                "SELECT s.userId, s.activeOrganizationId FROM eligible_session s
        JOIN user u ON u.id=s.userId WHERE s.id=? AND s.expiresAt>?2 AND s.allowedFrom<=?2
        AND u.role IN ('user','admin','superadmin')",
                params![session, now()],
            )
            .await?
            .next()
            .await?
            .ok_or(err(401, "UNAUTHORIZED"))?;
        let user = row.get::<String>(0)?;
        let active = row.get::<Option<String>>(1)?;
        if path == "/organization/create" || path == "/organization/list" {
            return org::start(db, session, &user, path, b).await;
        }
        let org = active.ok_or(err(400, "NO_ACTIVE_ORGANIZATION"))?;
        let denied = err(403, "YOU_ARE_NOT_ALLOWED_TO_ACCESS_THIS_ORGANIZATION");
        if b.get("organizationId").is_some_and(|v| v != &org) {
            return Err(denied);
        }
        let role = db
            .query(
                "SELECT role FROM member WHERE userId=? AND organizationId=?",
                params![user.clone(), org.clone()],
            )
            .await?
            .next()
            .await?
            .ok_or(denied)?
            .get(0)?;
        let a = Actor { user, org, role };
        match path {
            "/organization/remove-member" => org::remove(db, &a, b, self.teams).await,
            _ if self.teams => teams::route(db, &a, path, b).await,
            _ => Err(err(404, "NOT_FOUND")),
        }
    }
    pub async fn provision(
        self,
        db: &Connection,
        owner: &str,
        name: &str,
        slug: &str,
    ) -> Result<Value> {
        provision::provision(db, owner, name, slug, self.teams).await
    }
}

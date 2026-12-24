//! Server-only operations. Never accept a session ID directly from HTTP.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
pub mod connection;
use connection::Source;
use libsql::TransactionBehavior;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uuid::Uuid;
#[path = "routes/issue.rs"]
mod issue;
#[path="routes/manage.rs"]
mod manage;
pub use manage::delete_all_expired_api_keys;
#[path = "routes/keys.rs"]
mod keys;
#[path = "routes/output.rs"]
mod output;
#[path = "routes/verify.rs"]
mod verify;
pub use verify::{verify_key, verify_key_with};
pub mod direct;
pub mod provenance;
mod store;
mod list;
mod policy;
pub use policy::{KeyPolicy, Issuance};
use auth_core::storage::keys::{NewKey, Op};
pub use store::Compiler;
use store::Store;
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
pub async fn call(db: &impl Source, session_id: &str, path: &str, body: Value) -> Result<Value> {
    call_with(direct::build, db, session_id, path, body).await
}
pub async fn call_with(
    compile: impl Compiler,
    db: &impl Source,
    session_id: &str,
    path: &str,
    body: Value,
) -> Result<Value> {
    let tx = db
        .auth_connection()
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    let result = dispatch(Store(&tx, compile), session_id, path, &body).await;
    if result.is_ok() {
        tx.commit().await?;
    } else {
        tx.rollback().await?;
    }
    result
}
async fn dispatch(
    db: Store<'_, impl Compiler>,
    session: &str,
    path: &str,
    b: &Value,
) -> Result<Value> {
    let row = db
        .query(Op::Actor(session, now()))
        .await?
        .next()
        .await?
        .ok_or(err(401, "UNAUTHORIZED"))?;
    let user = row.get::<String>(0)?;
    let active = row.get::<Option<String>>(1)?;
    let org = active.ok_or(err(400, "NO_ACTIVE_ORGANIZATION"))?;
    let denied = err(403, "YOU_ARE_NOT_ALLOWED_TO_ACCESS_THIS_ORGANIZATION");
    if b.get("organizationId").is_some_and(|v| v != &org) {
        return Err(denied);
    }
    let role = db
        .query(Op::Role(&user, &org))
        .await?
        .next()
        .await?
        .ok_or(denied)?
        .get(0)?;
    let a = Actor { user, org, role };
    keys::route(db, &a, path, b).await
}

#[test]
fn upstream_1731_hash_vector() {
    // @better-auth/api-key 1.7.32 defaultKeyHasher("offline-fixture-only")
    assert_eq!(
        hash("offline-fixture-only"),
        "xb9DBHs-jRlku9w4V1e9r7MjxE6tFJymHjbXchmyW8Q"
    );
}
pub use auth_core::KeyConfig;
pub fn api_key(configs: Vec<KeyConfig>) -> auth_core::Plugin {
    auth_core::Plugin::ApiKey(configs)
}

#[test]
fn stored_digest_format() {
    assert_eq!(
        hash("fixture"),
        "8W0F7GspJI0sYa2x6SY_eOT3us4blVAUotF4cs_kBk0"
    );
}

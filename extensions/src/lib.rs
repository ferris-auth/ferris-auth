//! Scratch facade only. The host registers the built-in and external plugins.
use libsql::Connection;
use serde_json::Value;
pub mod organization;
pub use auth_api_key::verify_key;
pub use organization::{ApiError, Organization};

pub async fn call(
    db: &Connection,
    session: &str,
    path: &str,
    body: Value,
) -> Result<Value, ApiError> {
    if path.starts_with("/api-key/") {
        return auth_api_key::call(db, session, path, body)
            .await
            .map_err(|e| ApiError {
                code: e.code,
                status: e.status,
            });
    }
    Organization { teams: true }
        .call(db, session, path, body)
        .await
}
pub async fn provision(
    db: &Connection,
    owner: &str,
    name: &str,
    slug: &str,
) -> Result<Value, ApiError> {
    Organization { teams: true }
        .provision(db, owner, name, slug)
        .await
}

use std::{io, sync::Arc, time::Instant};

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderValue, StatusCode},
    middleware,
    routing::{get, post},
};
use libsql::{Database, Row};
use serde::Serialize;
use tokio::sync::Mutex;

#[path = "../plugins/admin/mod.rs"]
mod admin;
#[path = "../api/mod.rs"]
mod api;
#[path = "../cookies/mod.rs"]
mod cookie;
mod cors;
#[path = "../crypto/password.rs"]
mod credentials;
mod errors;
mod identity;
#[path = "../api/routes/issue.rs"]
mod issue;
mod origin;
#[path = "../api/routes/password.rs"]
mod password;
#[path = "../db/mod.rs"]
mod schema;
#[path = "../api/routes/session.rs"]
mod session;
#[path = "../plugins/username/mod.rs"]
mod sign_in;
#[cfg(test)]
mod tests;
mod workspace;

pub use schema::migrate;

struct Auth {
    identity: identity::Settings,
    database: Arc<Database>,
    origin: HeaderValue,
    attempts: Arc<Mutex<(Instant, u8)>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct User {
    created_at: String,
    updated_at: String,
    image: Option<String>,
    banned: bool,
    ban_reason: Option<String>,
    ban_expires: Option<String>,
    id: String,
    name: String,
    username: String,
    email: String,
    email_verified: bool,
    two_factor_enabled: bool,
    display_username: String,
    role: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Session {
    created_at: String,
    updated_at: String,
    ip_address: String,
    user_agent: String,
    active_team_id: Option<String>,
    id: String,
    user_id: String,
    #[serde(serialize_with = "users::date")]
    expires_at: i64,
    active_organization_id: String,
    home: bool,
    impersonated_by: Option<String>,
}

#[derive(Serialize)]
struct SessionResponse {
    user: User,
    session: Session,
}

type AuthResult<T> = Result<T, (StatusCode, &'static str)>;

fn unavailable(_: impl std::fmt::Display) -> (StatusCode, &'static str) {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        "Authentication temporarily unavailable",
    )
}

fn build(database: Arc<Database>, origin: HeaderValue, identity: identity::Settings) -> Router {
    let auth = Arc::new(Auth {
        database,
        identity,
        origin,
        attempts: Arc::new(Mutex::new((Instant::now(), 0))),
    });
    Router::new()
        .route("/sign-in/username", post(sign_in::sign_in))
        .route("/change-password", post(password::change))
        .route("/get-session", get(session::get_session))
        .route("/sign-out", post(session::sign_out))
        .layer(DefaultBodyLimit::max(4096))
        .merge(api::routes())
        .merge(identity::routes(&auth))
        .layer(middleware::from_fn_with_state(
            auth.clone(),
            cors::browser_origin,
        ))
        .with_state(auth)
}

mod users;
use users::read_user;

fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock predates Unix epoch")
        .as_millis() as i64
}
pub fn router(db: Arc<Database>, config: crate::Config) -> io::Result<Router> {
    origin::validate(&config.origin)?;
    let h = HeaderValue::from_str(&config.origin).map_err(io::Error::other)?;
    let identity = identity::configure(config)?;
    Ok(Router::new().nest("/api/auth", build(db, h, identity)))
}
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
    admin::insert_admin(db, user, email, hash).await
}

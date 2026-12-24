use std::{io, sync::Arc, time::Instant};

use crate::storage::Database;
use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderValue, StatusCode},
    middleware,
    routing::{get, post},
};
use serde::Serialize;
use tokio::sync::Mutex;

#[path = "../plugins/admin/mod.rs"]
pub(crate) mod admin;
#[path = "../api/mod.rs"]
mod api;
pub(crate) use api::error_message;
#[path = "../cookies/mod.rs"]
pub(crate) mod cookie;
mod cors;
#[path = "../crypto/password.rs"]
pub(crate) mod credentials;
mod errors;
mod identity;
#[path = "../api/routes/issue.rs"]
mod issue;
pub(crate) mod managed;
pub(crate) mod key_session;
mod origin;
#[path = "../api/routes/password.rs"]
mod password;
pub(crate) mod principal;
#[path = "../db/mod.rs"]
pub(crate) mod schema;
#[path = "../api/routes/session.rs"]
mod session;
#[path = "../plugins/username/mod.rs"]
mod sign_in;
#[cfg(test)]
mod tests;
mod workspace;

pub use admin::{bootstrap, bootstrap_with};

struct Auth {
    adapter: crate::adapters::Adapter,
    managed: Option<managed::HostIdentity>,
    plugins: auth_core::Registry,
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

fn build(
    database: Arc<Database>,
    origin: HeaderValue,
    identity: identity::Settings,
    plugins: auth_core::Registry,
    managed: Option<managed::HostIdentity>,
    adapter: crate::adapters::Adapter,
) -> Router {
    let auth = Arc::new(Auth {
        managed,
        adapter,
        plugins,
        database,
        identity,
        origin,
        attempts: Arc::new(Mutex::new((Instant::now(), 0))),
    });
    let mut r = Router::new()
        .route("/get-session", get(session::get_session))
        .route("/sign-out", post(session::sign_out));
    let management = managed.is_none();
    if auth.plugins.has("username") {
        r = sign_in::mount(r, !management);
    }
    if management {
        r = api::mount_management(r, &auth.plugins);
    }
    r.layer(DefaultBodyLimit::max(4096))
        .merge(identity::routes(&auth))
        .layer(middleware::from_fn_with_state(auth.clone(), cors::browser_origin))
        .with_state(auth)
}

mod users;
use users::read_user;

pub(crate) fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock predates Unix epoch")
        .as_millis() as i64
}
pub(crate) fn router(
    db: Arc<Database>,
    config: crate::Config,
    p: auth_core::Registry,
    adapter: crate::adapters::Adapter,
) -> io::Result<Router> {
    origin::validate(&config.origin)?;
    let h = HeaderValue::from_str(&config.origin).map_err(io::Error::other)?;
    let identity = identity::configure(config, &p)?;
    Ok(Router::new().nest("/api/auth", build(db, h, identity, p, None, adapter)))
}

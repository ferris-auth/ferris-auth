//! Independent Rust implementation targeting Better Auth 1.7.32.
mod auth;
mod builder;
#[cfg(feature="sea-orm")]
pub mod provider;
mod secrets;
pub use auth::{bootstrap, bootstrap_with};
pub use auth::managed::{HostIdentity, SessionProjection};
pub use builder::Builder;
pub use auth::key_session::ApiKeyRequestSessions;
pub use auth::schema::native as native_sqlite;

pub struct Config {
    pub origin: String,
    pub factor_keyring: Option<zeroize::Zeroizing<String>>,
    pub turnstile: Option<(String, String)>,
}
pub mod plugins;

pub mod adapters;

mod storage;

#[cfg(feature = "postgres")]
mod postgres;
#[cfg(feature = "postgres")]
pub use postgres::Postgres;
pub use auth::server::ServerApi;

//! Private Rust implementation targeting Better Auth 1.7.31.
mod auth;
mod secrets;
pub use auth::{bootstrap, migrate, router};
pub use auth_extensions::{provision, verify_key};
pub struct Config {
    pub origin: String,
    pub factor_keyring: Option<zeroize::Zeroizing<String>>,
    pub turnstile: Option<(String, String)>,
}
pub mod plugins;

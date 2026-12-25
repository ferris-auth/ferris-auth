/// Activate JWT routes with an explicitly configured server signing key.
pub fn jwt() -> auth_core::Plugin {
    auth_core::Plugin::Jwt
}
#[cfg(feature = "sea-orm")]
mod signer;
#[cfg(feature = "sea-orm")]
pub(crate) use signer::Key;

#[cfg(feature = "sea-orm")]
mod lifecycle;
#[cfg(feature = "sea-orm")]
mod routes;
#[cfg(feature = "sea-orm")]
mod tokens;
#[cfg(feature = "sea-orm")]
pub use lifecycle::Jwt;
#[cfg(feature = "sea-orm")]
mod options;
#[cfg(feature = "sea-orm")]
pub use options::JwtOptions;
#[cfg(feature = "sea-orm")]
pub use routes::SessionClaims;
#[cfg(feature = "sea-orm")]
mod stored;
#[cfg(feature = "sea-orm")]
pub use stored::StoredJwt;

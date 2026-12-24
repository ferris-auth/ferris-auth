/// Activate JWT routes with an explicitly configured server signing key.
pub fn jwt() -> auth_core::Plugin {
    auth_core::Plugin::Jwt
}
#[cfg(feature = "sea-orm")]
mod signer;
#[cfg(feature = "sea-orm")]
pub(crate) use signer::Key;

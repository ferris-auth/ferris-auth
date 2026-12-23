//! JWT is unavailable until a supported signer and key store are configured.
pub fn jwt() -> auth_core::Plugin {
    auth_core::Plugin::Jwt
}

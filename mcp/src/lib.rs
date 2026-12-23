//! Decorates the provider declaration. Activation is unsupported.
pub fn mcp() -> auth_core::Plugin {
    let mut p = auth_oauth_provider::oauth_provider();
    if let auth_core::Plugin::OAuthProvider { ref mut mcp } = p {
        *mcp = true
    }
    p
}

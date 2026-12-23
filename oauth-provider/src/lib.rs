pub fn oauth_provider() -> auth_core::Plugin {
    auth_core::Plugin::OAuthProvider { mcp: false }
}

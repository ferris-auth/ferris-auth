/// Seconds, measured from issuance for tokens and generation for keys.
#[derive(Clone)]
pub struct JwtOptions {
    /// A literal GET path relative to the authentication mount.
    pub jwks_path: String,
    pub issuer: String,
    pub audience: String,
    pub lifetime: u32,
    pub rotation: Option<u32>,
    pub grace: u32,
}
impl JwtOptions {
    pub(super) fn valid(&self) -> bool {
        safe_path(&self.jwks_path)
            && !self.issuer.trim().is_empty()
            && !self.audience.trim().is_empty()
            && self.lifetime > 0
            && self.rotation != Some(0)
    }
    pub fn new(base: &str) -> Self {
        Self {
            jwks_path: "/jwks".into(),
            issuer: base.into(),
            audience: base.into(),
            lifetime: 900,
            rotation: None,
            grace: 30 * 86400,
        }
    }
}

// Only literal segments can be mounted without Axum interpreting a route pattern.
fn safe_path(path: &str) -> bool {
    path != "/token"
        && path.starts_with('/')
        && !path.contains("..")
        && path[1..].split('/').all(|s| {
            !s.is_empty()
                && s != "."
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b))
        })
}

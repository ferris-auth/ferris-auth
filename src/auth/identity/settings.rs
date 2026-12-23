use super::*;

#[derive(Default)]
pub(crate) struct Settings {
    pub(super) enabled: Option<Enabled>,
    pub(super) captcha: Option<turnstile::Gate>,
}
pub(super) struct Enabled {
    pub keys: Keyring,
    pub web: Webauthn,
}
impl Enabled {
    pub(super) fn new(origin: &str, keys: Keyring) -> io::Result<Self> {
        let bad = || io::Error::other("Invalid WebAuthn origin");
        let url = Url::parse(origin).map_err(|_| bad())?;
        if url.scheme() != "https" || url.origin().ascii_serialization() != origin {
            return Err(bad());
        }
        let web = WebauthnBuilder::new(url.domain().ok_or_else(bad)?, &url)
            .and_then(|b| b.rp_name("Workspace").build())
            .map_err(|_| bad())?;
        Ok(Self { keys, web })
    }
}

impl Settings {
    pub(super) fn advanced(&self) -> AuthResult<&Enabled> {
        self.enabled.as_ref().ok_or_else(denied)
    }
    pub(in crate::auth) async fn challenge(&self, token: Option<String>) -> AuthResult<()> {
        if let Some(gate) = &self.captcha {
            gate.check(token.ok_or_else(denied)?).await?;
        }
        Ok(())
    }
}
pub(super) async fn config(State(auth): State<Arc<Auth>>) -> Json<Value> {
    Json(json!({"enabled":auth.identity.enabled.is_some(),
        "siteKey":auth.identity.captcha.as_ref().map(|g|&g.site)}))
}

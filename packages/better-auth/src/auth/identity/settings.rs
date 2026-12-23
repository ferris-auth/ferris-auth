use super::*;

#[derive(Default)]
pub(crate) struct Settings {
    pub(super) enabled: Option<Enabled>,
    pub(super) captcha: Option<turnstile::Gate>,
}
pub(super) struct Enabled {
    pub keys: Option<Keyring>,
    pub web: Webauthn,
}
impl Enabled {
    pub(super) fn new(origin: &str, keys: Option<Keyring>) -> io::Result<Self> {
        let web = auth_passkey::relying_party(origin)?;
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

impl Settings {
    pub(in crate::auth) fn set_context(&mut self, value: &'static str) {
        if let Some(keys) = self.enabled.as_mut().and_then(|e| e.keys.as_mut()) {
            keys.context = value;
        }
    }
}

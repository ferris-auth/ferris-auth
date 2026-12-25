use super::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};
use std::{future::Future, pin::Pin};

pub enum Lookup<'a> {
    Browser(&'a HeaderMap),
    Session(&'a str),
}
pub type Resolved<'a> = Pin<Box<dyn Future<Output = Result<Account>> + Send + 'a>>;

/// The host owns session eligibility, private keys and JWT validation.
/// Resolve within the supplied transaction and reject stale sessions.
pub trait Host: Send + Sync {
    fn resolve<'a>(&'a self, c: &'a Connection, lookup: Lookup<'a>) -> Resolved<'a>;
    fn public_key(&self) -> Value;
    fn issue(&self, typ: &str, claims: &Value) -> Option<String>;
    fn verify(&self, raw: &str, typ: &str, issuer: &str, audience: &str) -> Option<Value>;
}

pub(super) struct Key {
    pub id: String,
    pub jwk: Value,
    host: Arc<dyn Host>,
}
impl Key {
    pub fn new(host: Arc<dyn Host>) -> io::Result<Self> {
        let jwk = host.public_key();
        let id = jwk["kid"].as_str().ok_or_else(fail)?.to_owned();
        if jwk["alg"] != "EdDSA"
            || jwk["kty"] != "OKP"
            || jwk["crv"] != "Ed25519"
            || jwk.get("d").is_some()
            || !jwk["x"].is_string()
            || id.is_empty()
        {
            return Err(fail());
        }
        Ok(Self { id, jwk, host })
    }
}
impl std::ops::Deref for Key {
    type Target = dyn Host;
    fn deref(&self) -> &Self::Target {
        self.host.as_ref()
    }
}

impl Service {
    pub async fn browser_account(&self, c: &Connection, h: &HeaderMap) -> Result<Account> {
        self.key.resolve(c, Lookup::Browser(h)).await
    }
    pub async fn session_account(&self, c: &Connection, id: &str) -> Result<Account> {
        self.key.resolve(c, Lookup::Session(id)).await
    }
    pub(super) fn approved(&self, a: &Account) -> Result<()> {
        ensure((self.permit)(a))
    }
    pub fn registered(&self) -> Option<&Client> {
        self.client.as_deref()
    }
}
impl Server {
    /// Scope is a routing hint only. Always call authorized in the resource transaction.
    pub fn presented_scope(&self, raw: &str) -> Result<String> {
        Ok(claims::text(&self.verify_access(raw)?, "scope")?.to_owned())
    }
    pub async fn authorized(&self, tx: &Connection, raw: &str) -> Result<Account> {
        access::current(self, tx, raw, &self.verify_access(raw)?).await
    }
}
pub(super) fn digest(raw: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(raw.as_bytes()))
}
pub(super) fn random_token() -> String {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).expect("secure randomness unavailable");
    URL_SAFE_NO_PAD.encode(bytes)
}
pub(super) fn now_millis() -> i64 {
    std::time::UNIX_EPOCH
        .elapsed()
        .expect("system clock predates Unix epoch")
        .as_millis() as i64
}

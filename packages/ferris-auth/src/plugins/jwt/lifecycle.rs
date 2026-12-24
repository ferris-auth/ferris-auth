use super::Key;
use jsonwebtoken::DecodingKey;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use zeroize::Zeroizing;

/// Seconds, measured from issuance for tokens and generation for keys.
#[derive(Clone)]
pub struct JwtOptions {
    pub issuer: String,
    pub audience: String,
    pub lifetime: u32,
    pub rotation: Option<u32>,
    pub grace: u32,
}
impl JwtOptions {
    pub(super) fn valid(&self) -> bool {
        !self.issuer.trim().is_empty()
            && !self.audience.trim().is_empty()
            && self.lifetime > 0
            && self.rotation != Some(0)
    }
    pub fn new(base: &str) -> Self {
        Self {
            issuer: base.into(),
            audience: base.into(),
            lifetime: 900,
            rotation: None,
            grace: 30 * 86400,
        }
    }
}

struct Retired {
    until: i64,
    jwk: Value,
    public: DecodingKey,
}
pub(super) struct Keys {
    pub active: Key,
    expires: Option<i64>,
    old: Vec<Retired>,
}
impl Keys {
    fn generate() -> Option<Key> {
        let mut seed = Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut *seed).ok()?;
        Key::from_seed(&uuid::Uuid::now_v7().to_string(), &seed)
    }
    pub fn lookup(&self, kid: &str) -> Option<&DecodingKey> {
        if self.active.id == kid {
            return Some(&self.active.public);
        }
        self.old
            .iter()
            .find(|k| k.jwk["kid"] == kid)
            .map(|k| &k.public)
    }
}
/// Clone this handle to share one process-local session authority.
#[derive(Clone)]
pub struct Jwt {
    pub(super) options: Arc<JwtOptions>,
    keys: Arc<Mutex<Keys>>,
}
pub(super) fn now() -> i64 {
    crate::auth::now_millis() / 1000
}
impl Jwt {
    pub fn new(options: JwtOptions) -> Option<Self> {
        if !options.valid() {
            return None;
        }
        let keys = Keys {
            active: Keys::generate()?,
            expires: options
                .rotation
                .map(|r| crate::auth::now_millis() + 1000 * i64::from(r)),
            old: Vec::new(),
        };
        Some(Self {
            options: Arc::new(options),
            keys: Arc::new(Mutex::new(keys)),
        })
    }
    pub(super) fn current(&self, force: bool) -> Option<std::sync::MutexGuard<'_, Keys>> {
        let mut k = self.keys.lock().ok()?;
        let t = crate::auth::now_millis();
        k.old.retain(|p| p.until > t);
        if force || k.expires.is_some_and(|e| e <= t) {
            let until = k.expires.unwrap_or(t).min(t) + 1000 * i64::from(self.options.grace);
            let prev = std::mem::replace(&mut k.active, Keys::generate()?);
            if until > t {
                k.old.push(Retired {
                    until,
                    jwk: prev.jwk,
                    public: prev.public,
                });
            }
            k.expires = self.options.rotation.map(|r| t + 1000 * i64::from(r));
        }
        Some(k)
    }
    /// Retire the signer immediately. Only public material survives during grace.
    pub fn rotate(&self) -> Option<String> {
        Some(self.current(true)?.active.id.clone())
    }
    pub fn get_jwks(&self) -> Option<Value> {
        let k = self.current(false)?;
        let keys: Vec<_> = std::iter::once(&k.active.jwk)
            .chain(k.old.iter().map(|p| &p.jwk))
            .collect();
        Some(json!({"keys":keys}))
    }
}

// Internal storage snapshot.
impl Jwt {
    pub(super) fn snapshot(
        options: Arc<JwtOptions>,
        active: Key,
        retired: Vec<(Key, i64)>,
    ) -> Self {
        let old = retired
            .into_iter()
            .map(|(k, until)| Retired {
                until,
                jwk: k.jwk,
                public: k.public,
            })
            .collect();
        Self {
            options,
            keys: Arc::new(Mutex::new(Keys {
                active,
                expires: None,
                old,
            })),
        }
    }
}

use super::{Jwt, JwtOptions, Key, SessionClaims};
use crate::{
    secrets::Keyring,
    storage::{Connection, Source},
};
use serde_json::Value;
use std::sync::Arc;
mod queries;
mod record;
mod transaction;

/// Encrypted, shared session keys. Use a dedicated wrapping keyring per issuer.
#[derive(Clone)]
pub struct StoredJwt {
    options: Arc<JwtOptions>,
    ring: Arc<Keyring>,
}

impl StoredJwt {
    pub fn new(options: JwtOptions, keyring: &str) -> Option<Self> {
        if !options.valid() {
            return None;
        }
        Some(Self {
            options: Arc::new(options),
            ring: Arc::new(Keyring::from_json(keyring).ok()?),
        })
    }

    /// Explicit enrollment. A missing row during normal use never silently enrolls.
    pub async fn initialize(&self, db: &impl Source) -> Option<Value> {
        self.run(db, Mode::Enroll, |j| j.get_jwks()).await
    }
    pub async fn rotate(&self, db: &impl Source) -> Option<Value> {
        self.run(db, Mode::Rotate, |j| j.get_jwks()).await
    }
    pub async fn get_jwks(&self, db: &impl Source) -> Option<Value> {
        self.run(db, Mode::Use, |j| j.get_jwks()).await
    }
    pub async fn sign_jwt(&self, db: &impl Source, payload: Value) -> Option<String> {
        self.run(db, Mode::Use, |j| j.sign_jwt(payload)).await
    }
    pub async fn get_token(&self, db: &impl Source, user: SessionClaims) -> Option<String> {
        self.run(db, Mode::Use, |j| j.get_token(user)).await
    }
    pub async fn verify_jwt(
        &self,
        db: &impl Source,
        token: &str,
        issuer: Option<&str>,
    ) -> Option<Value> {
        self.run(db, Mode::Use, |j| j.verify_jwt(token, issuer))
            .await
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Enroll,
    Rotate,
    Use,
}
mod routes;

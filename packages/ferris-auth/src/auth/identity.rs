use super::{
    Auth, AuthResult, SessionResponse, User, now_millis, session::session_for_headers, unavailable,
};
use crate::secrets::{Keyring, Store};
use crate::storage::Connection;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode as Code},
    routing::{get, post},
};
#[cfg(test)]
use libsql::params;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{io, sync::Arc};
use uuid::Uuid;
use webauthn_rs::prelude::Webauthn;
use zeroize::Zeroizing;

#[path = "../plugins/two-factor/mod.rs"]
mod factors;
mod passkeys;
mod settings;
mod turnstile;
pub(super) use factors::factor;
pub(super) use settings::Settings;
#[cfg(test)]
mod tests;

fn id() -> String {
    Uuid::now_v7().to_string()
}
pub(super) fn denied() -> (Code, &'static str) {
    (Code::UNAUTHORIZED, "Authentication required")
}
fn bad() -> (Code, &'static str) {
    (Code::BAD_REQUEST, "Invalid request")
}

async fn current(auth: &Auth, h: &HeaderMap) -> AuthResult<SessionResponse> {
    session_for_headers(auth, h).await?.ok_or_else(denied)
}

async fn recheck(auth: &Auth, h: &HeaderMap, password: String) -> AuthResult<SessionResponse> {
    let password = Zeroizing::new(password);
    let s = current(auth, h).await?;
    let attempts = super::sign_in::admit(auth)?;
    let db = auth.database.connect().map_err(unavailable)?;
    let hash = auth
        .adapter
        .credential(&db, &s.user.id)
        .await
        .map_err(unavailable)?
        .ok_or_else(denied)?;
    let (ok, mut attempts) = tokio::task::spawn_blocking(move || {
        (
            super::credentials::verify_password(&password, Some(&hash)),
            attempts,
        )
    })
    .await
    .map_err(unavailable)?;
    if !ok {
        return Err(denied());
    }
    attempts.1 = 0;
    drop(attempts);
    let fresh = current(auth, h).await?;
    if s.session.id != fresh.session.id {
        return Err(denied());
    }
    Ok(fresh)
}

pub(super) fn routes(auth: &Auth) -> Router<Arc<Auth>> {
    let mut router = Router::new().route("/identity/config", get(settings::config));
    if auth.plugins.has("two-factor") {
        router = router.merge(factors::routes());
        if auth.managed.is_none_or(|policy| policy.expose_management_routes) {
            router = router.merge(factors::standalone());
        }
    }
    if auth.plugins.has("passkey") {
        let legacy = auth.managed.is_some_and(|policy| policy.legacy_passkey_routes);
        router = router.merge(auth_passkey::routes::<Auth>(legacy));
    }
    router.layer(axum::extract::DefaultBodyLimit::max(32768))
}
pub(super) fn configure(c: crate::Config, p: &auth_core::Registry) -> io::Result<Settings> {
    let enabled = if p.has("two-factor") || p.has("passkey") {
        Some(settings::Enabled::new(
            &c.origin,
            c.factor_keyring
                .map(|k| Keyring::from_json(&k))
                .transpose()?,
        )?)
    } else {
        None
    };
    let captcha = match c.turnstile {
        Some((site, secret)) => turnstile::configure(&c.origin, Some(site), Some(secret))?,
        None => None,
    };
    Ok(Settings { enabled, captcha })
}

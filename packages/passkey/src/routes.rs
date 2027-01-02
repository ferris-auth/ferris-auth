use crate::host::{AuthResult, Host, Principal, Row, Storage};
use auth_core::storage::passkeys::{Op, Registration};
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode as Code},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;
use uuid::Uuid;
use webauthn_rs::prelude::*;

mod browser;
mod ceremony;
mod encoding;
mod finish;
mod manage;
mod metadata;
mod store;

pub fn routes<H: Host>(managed: bool) -> Router<Arc<H>> {
    let router = Router::new()
        .route("/passkey/register", post(register::<H>))
        .route("/passkey/login", post(login::<H>))
        .route("/passkey/finish", post(finish::complete::<H>))
        .route("/passkey", get(store::list::<H>))
        .route("/passkey/revoke", post(store::revoke::<H>));
    if managed {
        router
    } else {
        router
            .merge(manage::routes::<H>())
            .merge(browser::routes::<H>())
    }
}

fn denied() -> (Code, &'static str) {
    (Code::UNAUTHORIZED, "Authentication required")
}
fn bad() -> (Code, &'static str) {
    (Code::BAD_REQUEST, "Invalid request")
}
fn unavailable<T>(_: T) -> (Code, &'static str) {
    (
        Code::SERVICE_UNAVAILABLE,
        "Authentication temporarily unavailable",
    )
}
fn now_millis() -> i64 {
    std::time::UNIX_EPOCH
        .elapsed()
        .expect("system clock predates Unix epoch")
        .as_millis() as i64
}
fn id() -> String {
    Uuid::now_v7().to_string()
}

#[derive(Deserialize)]
struct Register {
    password: String,
}
#[derive(Deserialize)]
struct Login {
    username: String,
    turnstile: Option<String>,
}

async fn register<H: Host>(
    State(auth): State<Arc<H>>,
    h: HeaderMap,
    Json(input): Json<Register>,
) -> AuthResult<Json<Value>> {
    let (tx, s) = auth.begin_verified(&h, input.password).await?;
    let result = prepare(auth.as_ref(), &tx, s).await;
    auth.end(tx, result.is_ok()).await?;
    result
}

async fn prepare<H: Host>(auth: &H, db: &H::Db, s: Principal) -> AuthResult<Json<Value>> {
    let keys = store::load(auth, db, &s.id).await?;
    if keys.len() >= 10 {
        return Err(bad());
    }
    let ids = keys.iter().map(|k| k.cred_id().clone()).collect();
    let (options, state) = auth
        .web()?
        .start_passkey_registration(
            Uuid::parse_str(&s.id).map_err(unavailable)?,
            &s.username,
            &s.name,
            Some(ids),
        )
        .map_err(|_| bad())?;
    ceremony::start(
        auth,
        db,
        json!(options),
        json!({"register":state,"user":s.id,"session":s.session}),
    )
    .await
}

async fn login<H: Host>(
    State(auth): State<Arc<H>>,
    Json(input): Json<Login>,
) -> AuthResult<Json<Value>> {
    let (_attempt, name) = auth.admit_login(&input.username, input.turnstile).await?;
    let db = auth.connect()?;
    let user = auth
        .read(&db, Op::User(&name, now_millis()), store::first_text)
        .await?
        .into_iter()
        .next()
        .ok_or_else(denied)?;
    let keys = store::load(auth.as_ref(), &db, &user).await?;
    if keys.is_empty() {
        return Err(denied());
    }
    let (options, state) = auth
        .web()?
        .start_passkey_authentication(&keys)
        .map_err(|_| denied())?;
    ceremony::start(
        auth.as_ref(),
        &db,
        json!(options),
        json!({"login":state,"user":user}),
    )
    .await
}

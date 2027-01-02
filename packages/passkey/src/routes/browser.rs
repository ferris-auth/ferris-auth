use super::*;
use crate::options::{Authenticated, Extensions, Registered};
use axum::{
    extract::Query,
    http::header::{CACHE_CONTROL, COOKIE, SET_COOKIE},
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

mod authentication;
mod options;
mod registration;

pub(super) fn routes<H: Host>() -> Router<Arc<H>> {
    Router::new()
        .route(
            "/passkey/generate-register-options",
            get(options::register::<H>),
        )
        .route(
            "/passkey/generate-authenticate-options",
            get(options::login::<H>),
        )
        .route(
            "/passkey/verify-registration",
            post(registration::verify::<H>),
        )
        .route(
            "/passkey/verify-authentication",
            post(authentication::verify::<H>),
        )
}

const COOKIE_NAME: &str = "__Host-better-auth.better-auth-passkey";

async fn send<H: Host>(
    host: &H,
    db: &H::Db,
    mut options: Value,
    state: Value,
) -> AuthResult<Response> {
    let handle = ceremony::save(host, db, json!({"browser":state})).await?;
    let cookie =
        format!("{COOKIE_NAME}={handle}; Path=/; Max-Age=120; Secure; HttpOnly; SameSite=Strict");
    options["timeout"] = json!(60000);
    let mut cookie = axum::http::HeaderValue::from_str(&cookie).map_err(super::unavailable)?;
    cookie.set_sensitive(true);
    let mut response = ([(CACHE_CONTROL, "private, no-store")], Json(options)).into_response();
    response.headers_mut().insert(SET_COOKIE, cookie);
    Ok(response)
}

async fn take<H: Host>(host: &H, db: &H::Db, h: &HeaderMap, kind: &str) -> Result<Value, Response> {
    let missing = || {
        error(
            Code::BAD_REQUEST,
            "CHALLENGE_NOT_FOUND",
            "Challenge not found",
        )
    };
    let mut values = h
        .get_all(COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|v| v.trim().split_once('='))
        .filter(|(k, _)| *k == COOKIE_NAME)
        .map(|(_, v)| v);
    let handle = values.next().ok_or_else(missing)?;
    if values.next().is_some() {
        return Err(missing());
    }
    let mut state = ceremony::take(host, db, handle).await.map_err(|e| {
        if e.0 == Code::UNAUTHORIZED {
            missing()
        } else {
            e.into_response()
        }
    })?;
    if state["browser"]["type"] != kind {
        return Err(missing());
    }
    Ok(state["browser"].take())
}

fn error(status: Code, code: &str, message: &str) -> Response {
    (status, Json(json!({"code":code, "message":message}))).into_response()
}

fn extensions(out: &mut Value, hook: Option<Extensions>, h: &HeaderMap) -> AuthResult<()> {
    if let Some(hook) = hook {
        for (name, value) in hook(h)? {
            if out["extensions"].get(&name).is_none() {
                out["extensions"][&name] = value;
            }
        }
    }
    Ok(())
}

async fn descriptors<H: Host>(host: &H, db: &H::Db, user: &str) -> AuthResult<Value> {
    let rows = metadata::read(host, db, user).await?;
    let mut descriptors = Vec::new();
    for row in rows {
        let mut item = json!({"id":row["credentialID"], "type":"public-key"});
        if let Some(hints) = row["transports"].as_str().filter(|s| !s.is_empty()) {
            item["transports"] = json!(hints.split(',').collect::<Vec<_>>());
        }
        descriptors.push(item);
    }
    Ok(Value::Array(descriptors))
}

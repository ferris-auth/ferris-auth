use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use serde::Deserialize;
use tokio::task::spawn_blocking;
use zeroize::Zeroizing;

use super::{
    Auth, AuthResult, User,
    credentials::{normalize_username, valid_password, verify_password},
    read_user,
    session::create_session,
    unavailable,
};

const LOGIN_WINDOW: Duration = Duration::from_secs(60);
const MAX_ATTEMPTS: u8 = 10;

#[derive(Deserialize)]
pub(super) struct Credentials {
    username: String,
    password: String,
    code: Option<String>,
    turnstile: Option<String>,
}

fn denied() -> (StatusCode, &'static str) {
    (StatusCode::UNAUTHORIZED, "Invalid username or password")
}

fn throttled() -> (StatusCode, &'static str) {
    (
        StatusCode::TOO_MANY_REQUESTS,
        "Too many attempts. Try again shortly.",
    )
}

pub(super) fn admit(auth: &Auth) -> AuthResult<tokio::sync::OwnedMutexGuard<(Instant, u8)>> {
    let mut attempts = auth
        .attempts
        .clone()
        .try_lock_owned()
        .map_err(|_| throttled())?;
    if attempts.0.elapsed() >= LOGIN_WINDOW {
        *attempts = (Instant::now(), 0);
    }
    if attempts.1 >= MAX_ATTEMPTS {
        return Err(throttled());
    }
    attempts.1 += 1;

    Ok(attempts)
}

pub(super) async fn sign_in(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> AuthResult<Response> {
    for key in ["username", "password"] {
        if body.get(key).is_none() {
            let msg = format!("[body.{key}] Invalid input: expected string, received undefined");
            return Ok(super::errors::error(
                StatusCode::BAD_REQUEST,
                "VALIDATION_ERROR",
                &msg,
            ));
        }
    }
    let input: Credentials =
        serde_json::from_value(body).map_err(|_| (StatusCode::BAD_REQUEST, "Invalid request"))?;
    let password = Zeroizing::new(input.password);
    let username = normalize_username(&input.username).ok_or_else(denied)?;
    if !valid_password(&password) {
        return Err(denied());
    }
    let attempts = admit(&auth)?;
    auth.identity.challenge(input.turnstile).await?;
    let connection = auth.database.connect().map_err(unavailable)?;
    use crate::adapters::Operation;
    let record: Option<(Option<String>, User)> = auth
        .adapter
        .one(
            &connection,
            Operation::Login(auth.managed, &username, super::now_millis()),
            |r| {
                let u = read_user(r)?;
                Ok((r.optional_text("password")?, u))
            },
        )
        .await
        .map_err(unavailable)?;
    let (hash, user) = match record {
        Some((hash, user)) => (hash, Some(user)),
        None => (None, None),
    };

    // Keep the admission guard in the worker even if the request is canceled.
    let (verified, mut attempts) = spawn_blocking(move || {
        let verified = verify_password(&password, hash.as_deref());
        (verified, attempts)
    })
    .await
    .map_err(unavailable)?;
    let user = user.filter(|_| verified).ok_or_else(denied)?;
    super::identity::factor(&auth, &connection, &user, input.code).await?;
    attempts.1 = 0;
    create_session(&connection, &headers, user, &auth).await
}

use super::*;
use crate::auth::{credentials, errors::error};
use auth_core::username::{UsernameDisplayOptions, UsernameWriteOptions};
use axum::{Extension, response::IntoResponse};

mod profile;
mod store;
use profile::{Input, Profile};

pub(super) async fn handle(
    State(auth): State<Arc<Auth>>,
    username: Option<Extension<UsernameWriteOptions>>,
    display: Option<Extension<UsernameDisplayOptions>>,
    Json(mut input): Json<Input>,
) -> AuthResult<Response> {
    let password = Zeroizing::new(std::mem::take(&mut input.password));
    if auth.managed.is_some() || !auth.plugins.username_signup() {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    let (profile, challenge) = match input.validate(username.map(|v| v.0), display.map(|v| v.0)) {
        Ok(values) => values,
        Err(reply) => return Ok(reply),
    };
    if !valid_password(&password) {
        let (code, message) = if password.chars().count() < 15 {
            ("PASSWORD_TOO_SHORT", "Password too short")
        } else {
            ("PASSWORD_TOO_LONG", "Password too long")
        };
        return Ok(error(StatusCode::BAD_REQUEST, code, message));
    }

    let attempts = admit(&auth)?;
    auth.identity.challenge(challenge).await?;
    let (hash, _admission) =
        spawn_blocking(move || (credentials::hash_password(&password), attempts))
            .await
            .map_err(unavailable)?;
    let hash = Zeroizing::new(hash.map_err(unavailable)?);

    let db = auth.database.connect().map_err(unavailable)?;
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let reply = store::register(&auth, &tx, profile, &hash).await;
    if reply.as_ref().is_ok_and(|r| r.status().is_success()) {
        tx.commit().await
    } else {
        tx.rollback().await
    }
    .map_err(unavailable)?;
    reply
}

#[cfg(test)]
mod tests;

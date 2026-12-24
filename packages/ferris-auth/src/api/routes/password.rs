use std::sync::Arc;

use crate::adapters::Operation;
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};

use serde::Deserialize;
use zeroize::Zeroizing;

use super::{
    Auth, AuthResult,
    credentials::{hash_password, valid_password, verify_password},
    now_millis,
    session::session_for_headers,
    sign_in::admit,
    unavailable,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Change {
    current_password: String,
    new_password: String,
}

pub(super) async fn change(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    Json(input): Json<Change>,
) -> AuthResult<StatusCode> {
    let current = Zeroizing::new(input.current_password);
    let new = Zeroizing::new(input.new_password);
    let expired = (StatusCode::UNAUTHORIZED, "Sign in again.");
    let session = session_for_headers(&auth, &headers)
        .await?
        .ok_or(expired)?
        .session;
    if !valid_password(&new) || current == new {
        return Err((
            StatusCode::BAD_REQUEST,
            "Choose a different password of 15–128 characters.",
        ));
    }
    let wrong = (
        StatusCode::BAD_REQUEST,
        "The current password is incorrect.",
    );
    if !valid_password(&current) {
        return Err(wrong);
    }
    let attempts = admit(&auth)?;
    let db = auth.database.connect().map_err(unavailable)?;
    let old = auth
        .adapter
        .credential(&db, &session.user_id)
        .await
        .map_err(unavailable)?
        .ok_or(wrong)?;

    let (old, hash, mut attempts) = tokio::task::spawn_blocking(move || {
        if !verify_password(&current, Some(&old)) {
            return Err(wrong);
        }
        let hash = hash_password(&new).map_err(unavailable)?;
        Ok((old, hash, attempts))
    })
    .await
    .map_err(unavailable)??;

    // Recheck both the verified credential and the session after hashing.
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let statement = Operation::Password {
        user: &session.user_id,
        keep: &session.id,
        old: &old,
        new: &hash,
        now: now_millis(),
    };
    let changed = auth
        .adapter
        .execute(&tx, statement)
        .await
        .map_err(unavailable)?;
    if changed != 1 {
        tx.rollback().await.map_err(unavailable)?;
        return Err(expired);
    }
    auth.adapter
        .execute(&tx, Operation::RevokeOthers(&session.user_id, &session.id))
        .await
        .map_err(unavailable)?;
    tx.commit().await.map_err(unavailable)?;
    attempts.1 = 0;
    Ok(StatusCode::NO_CONTENT)
}

use super::*;
use crate::auth::{credentials, identity::denied, sign_in::admit};
use axum::{Extension, http::HeaderMap};
use serde::Deserialize;
use zeroize::Zeroizing;
mod insert;
pub use insert::AdminDefaultRole;

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Data {
    role: Option<String>,
    username: Option<String>,
    display_username: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    email: String,
    name: String,
    password: Option<String>,
    role: Option<String>,
    #[serde(default)]
    data: Data,
}

fn forbidden() -> Response {
    error(
        S::FORBIDDEN,
        "YOU_ARE_NOT_ALLOWED_TO_CREATE_USERS",
        "You are not allowed to create users",
    )
}

pub(super) async fn handle(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    default_role: Option<Extension<AdminDefaultRole>>,
    Json(mut i): Json<Input>,
) -> AuthResult<Response> {
    let password = i.password.take().map(Zeroizing::new);
    let actor = session::session_for_headers(&a, &h).await?.ok_or_else(denied)?;
    if actor.user.role != "superadmin" {
        return Ok(forbidden());
    }
    let invalid = || error(S::BAD_REQUEST, "VALIDATION_ERROR", "Invalid request");
    if i.name.trim().is_empty() || i.name.len() > 256 || i.name.chars().any(char::is_control) {
        return Ok(invalid());
    }
    if i.role.is_some() && i.data.role.is_some() {
        return Ok(invalid());
    }
    i.role = i.role.or(i.data.role.take());
    if !matches!(i.role.as_deref(), None | Some("user" | "admin")) {
        return Ok(error(
            S::BAD_REQUEST,
            "YOU_ARE_NOT_ALLOWED_TO_SET_NON_EXISTENT_VALUE",
            "You are not allowed to set a non-existent role value",
        ));
    }
    let Some(email) =
        credentials::normalize_email(&i.email).filter(|e| e.split_once('@').unwrap().1.contains('.'))
    else {
        return Ok(error(S::BAD_REQUEST, "INVALID_EMAIL", "Invalid email"));
    };
    i.email = email;
    if let Some(raw) = &i.data.username {
        let normalized = match crate::auth::sign_in::input::validate(raw) {
            Ok(v) => v,
            Err(mut failure) => {
                *failure.status_mut() = S::BAD_REQUEST;
                return Ok(failure);
            }
        };
        i.data.display_username.get_or_insert(raw.clone());
        i.data.username = Some(normalized);
    }
    if i.data
        .display_username
        .as_ref()
        .is_some_and(|v| v.len() > 128 || v.chars().any(char::is_control))
    {
        return Ok(invalid());
    }
    let hash = if let Some(raw) = password {
        if !credentials::valid_password(&raw) {
            return Ok(invalid());
        }
        let guard = admit(&a)?;
        let (result, mut guard) =
            tokio::task::spawn_blocking(move || (credentials::hash_password(&raw), guard))
                .await
                .map_err(unavailable)?;
        let hash = Zeroizing::new(result.map_err(unavailable)?);
        guard.1 = 0;
        Some(hash)
    } else {
        None
    };
    let db = a.database.connect().map_err(unavailable)?;
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let reply = async {
        let current = session::lookup_on(&tx, &h, &a).await?.ok_or_else(denied)?;
        if current.session.id != actor.session.id
            || current.user.role != "superadmin"
            || current.user.id != actor.user.id
        {
            return Ok(forbidden());
        }
        insert::write(&a, &tx, i, hash, default_role.map(|v| v.0)).await
    }
    .await;
    if reply.as_ref().is_ok_and(|r| r.status().is_success()) {
        tx.commit().await
    } else {
        tx.rollback().await
    }
    .map_err(unavailable)?;
    reply
}

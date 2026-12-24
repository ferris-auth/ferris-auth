use super::*;
use crate::adapters::Operation::Admin;
use crate::auth::{admin::routes::support, errors::error, identity, now_millis, session};
use crate::storage::Connection;
use auth_core::{
    storage::admin::{Field, Op, Plan},
    username::{ImmutableUsername, UsernameDisplayOptions, UsernameWriteOptions},
};
use axum::{Extension, response::IntoResponse};
use serde_json::{Value, json};

pub(super) async fn handle(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    options: Option<Extension<UsernameWriteOptions>>,
    immutable: Option<Extension<ImmutableUsername>>,
    display_options: Option<Extension<UsernameDisplayOptions>>,
    Json(value): Json<Value>,
) -> AuthResult<Response> {
    if auth.managed.is_some() || support::present(&headers) {
        return Err(identity::denied());
    }
    let Some(fields) = value.as_object().filter(|f| {
        !f.is_empty()
            && f.keys()
                .all(|k| matches!(k.as_str(), "username" | "displayUsername"))
    }) else {
        return Ok(super::write::invalid());
    };
    let username = match fields.get("username") {
        Some(Value::String(value)) => match super::write::username(value, options.map(|e| e.0)) {
            Ok(name) => Some(name),
            Err(reply) => return Ok(reply),
        },
        Some(_) => return Ok(super::write::invalid()),
        None => None,
    };
    let display = match fields.get("displayUsername") {
        Some(Value::String(value)) => {
            match super::write::display(value, display_options.map(|e| e.0)) {
                Ok(name) => Some(name),
                Err(reply) => return Ok(reply),
            }
        }
        Some(_) => return Ok(super::write::invalid()),
        None => None,
    };
    let db = auth.database.connect().map_err(unavailable)?;
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let reply = apply(
        &auth,
        &tx,
        &headers,
        username.as_deref(),
        display.as_deref(),
        immutable.is_some(),
    )
    .await;
    if reply.as_ref().is_ok_and(|r| r.status().is_success()) {
        tx.commit().await
    } else {
        tx.rollback().await
    }
    .map_err(unavailable)?;
    reply
}

async fn apply(
    auth: &Auth,
    tx: &Connection,
    headers: &HeaderMap,
    username: Option<&str>,
    display: Option<&str>,
    immutable: bool,
) -> AuthResult<Response> {
    let current = session::lookup_on(tx, headers, auth)
        .await?
        .ok_or_else(identity::denied)?;
    let id = &current.user.id;
    if let Some(name) = username {
        if immutable && !current.user.username.is_empty() && current.user.username != name {
            return Ok(error(
                StatusCode::BAD_REQUEST,
                "USERNAME_IS_IMMUTABLE",
                "Username cannot be updated",
            ));
        }
        let plan = Plan {
            filter: Some((Field::Username, false, name.to_owned())),
            limit: 1,
            ..Plan::default()
        };
        let mut users = auth
            .adapter
            .query(tx, Admin(Op::Users(&plan)))
            .await
            .map_err(unavailable)?;
        if let Some(row) = users.next().await.map_err(unavailable)?
            && row.get::<String>(0).map_err(unavailable)? != *id
        {
            return Ok(error(
                StatusCode::BAD_REQUEST,
                "USERNAME_IS_ALREADY_TAKEN",
                "Username is already taken. Please try another.",
            ));
        }
    }
    let op = Admin(Op::Username(id, username, display, now_millis()));
    if auth.adapter.execute(tx, op).await.map_err(unavailable)? != 1 {
        return Err(unavailable("Username update did not affect one user"));
    }
    Ok(Json(json!({"status":true})).into_response())
}

#[cfg(test)]
mod tests;

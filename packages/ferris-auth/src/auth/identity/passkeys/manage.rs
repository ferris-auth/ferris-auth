use super::*;
use crate::auth::{errors::error, session::lookup_on};
use crate::storage::Connection;
use axum::response::{IntoResponse, Response};

pub(in crate::auth::identity) fn routes() -> Router<Arc<Auth>> {
    Router::new()
        .route("/passkey/list-user-passkeys", get(list))
        .route("/passkey/update-passkey", post(edit))
        .route("/passkey/delete-passkey", post(edit))
}

async fn list(State(auth): State<Arc<Auth>>, h: HeaderMap) -> AuthResult<Json<Vec<Value>>> {
    let c = auth.database.connect().map_err(unavailable)?;
    let tx = c.transaction().await.map_err(unavailable)?;
    let result = async {
        let s = lookup_on(&tx, &h, &auth).await?.ok_or_else(denied)?;
        Ok(Json(
            metadata::read(auth.adapter, &tx, &s.user.id)
                .await
                .map_err(unavailable)?,
        ))
    }
    .await;
    tx.rollback().await.map_err(unavailable)?;
    result
}

async fn edit(
    State(auth): State<Arc<Auth>>,
    h: HeaderMap,
    uri: axum::http::Uri,
    Json(body): Json<Value>,
) -> AuthResult<Response> {
    let c = auth.database.connect().map_err(unavailable)?;
    let tx = c
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let result = apply(&auth, &tx, &h, uri.path(), body).await;
    if result.as_ref().is_ok_and(|r| r.status().is_success()) {
        tx.commit().await.map_err(unavailable)?;
    } else {
        tx.rollback().await.map_err(unavailable)?;
    }
    result
}

async fn apply(
    auth: &Auth,
    db: &Connection,
    h: &HeaderMap,
    path: &str,
    body: Value,
) -> AuthResult<Response> {
    let s = lookup_on(db, h, auth).await?.ok_or_else(denied)?;
    let user = &s.user.id;
    let id = body["id"].as_str().ok_or_else(bad)?;
    let updating = path == "/passkey/update-passkey";
    let request = if updating {
        let name = body["name"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() <= 256)
            .ok_or_else(bad)?;
        Op::Rename(user, id, name)
    } else {
        Op::Revoke(user, id)
    };
    let count = auth
        .adapter
        .execute(db, Operation::Passkeys(request))
        .await
        .map_err(unavailable)?;
    if count != 1 {
        return Ok(error(Code::NOT_FOUND, "PASSKEY_NOT_FOUND", "Passkey not found"));
    }
    if !updating {
        return Ok(Json(json!({"status":true})).into_response());
    }
    let keys = metadata::read(auth.adapter, db, user)
        .await
        .map_err(unavailable)?;
    let key = keys.into_iter().find(|k| k["id"] == id).ok_or_else(bad)?;
    Ok(Json(json!({"passkey":key})).into_response())
}

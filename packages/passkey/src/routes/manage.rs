use super::*;

use axum::response::{IntoResponse, Response};

pub(super) fn routes<H: Host>() -> Router<Arc<H>> {
    Router::new()
        .route("/passkey/list-user-passkeys", get(list::<H>))
        .route("/passkey/update-passkey", post(edit::<H, true>))
        .route("/passkey/delete-passkey", post(edit::<H, false>))
}

async fn list<H: Host>(State(auth): State<Arc<H>>, h: HeaderMap) -> AuthResult<Json<Vec<Value>>> {
    let c = auth.connect()?;
    let tx = auth.begin(&c, false).await?;
    let result = async {
        let s = auth.current(&tx, &h).await?;
        Ok(Json(metadata::read(auth.as_ref(), &tx, &s.id).await?))
    }
    .await;
    auth.end(tx, false).await?;
    result
}

async fn edit<H: Host, const UPDATE: bool>(
    State(auth): State<Arc<H>>,
    h: HeaderMap,
    Json(body): Json<Value>,
) -> AuthResult<Response> {
    let c = auth.connect()?;
    let tx = auth.begin(&c, true).await?;
    let result = apply(auth.as_ref(), &tx, &h, UPDATE, body).await;
    auth.end(tx, result.as_ref().is_ok_and(|r| r.status().is_success()))
        .await?;
    result
}

async fn apply<H: Host>(
    auth: &H,
    db: &H::Db,
    h: &HeaderMap,
    updating: bool,
    body: Value,
) -> AuthResult<Response> {
    let s = auth.current(db, h).await?;
    let user = &s.id;
    let id = body["id"].as_str().ok_or_else(bad)?;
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
    if auth.write(db, request).await? != 1 {
        let msg = json!({"message":"Passkey not found","code":"PASSKEY_NOT_FOUND"});
        return Ok((Code::NOT_FOUND, Json(msg)).into_response());
    }
    if !updating {
        return Ok(Json(json!({"status":true})).into_response());
    }
    let keys = metadata::read(auth, db, user).await?;
    let key = keys.into_iter().find(|k| k["id"] == id).ok_or_else(bad)?;
    Ok(Json(json!({"passkey":key})).into_response())
}

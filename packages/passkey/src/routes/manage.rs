use super::*;
use axum::response::{IntoResponse, Response};

mod input;

pub(super) fn routes<H: Host>() -> Router<Arc<H>> {
    Router::new()
        .route("/passkey/list-user-passkeys", get(list::<H>))
        .route("/passkey/update-passkey", post(edit::<H, true>))
        .route("/passkey/delete-passkey", post(edit::<H, false>))
}

async fn list<H: Host>(State(auth): State<Arc<H>>, h: HeaderMap) -> AuthResult<Response> {
    run(&*auth, &h, None).await
}

struct Edit<'a> {
    id: &'a str,
    name: Option<&'a str>,
}

async fn edit<H: Host, const UPDATE: bool>(
    State(auth): State<Arc<H>>,
    h: HeaderMap,
    Json(body): Json<Value>,
) -> AuthResult<Response> {
    match input::parse(&body, UPDATE) {
        Ok(edit) => run(&*auth, &h, Some(edit)).await,
        Err(response) => Ok(response.into_response()),
    }
}

async fn run<H: Host>(auth: &H, h: &HeaderMap, edit: Option<Edit<'_>>) -> AuthResult<Response> {
    let c = auth.connect()?;
    let write = edit.is_some();
    let tx = auth.begin(&c, write).await?;
    let result = match auth.current(&tx, h).await {
        Err((Code::UNAUTHORIZED, _)) => {
            let msg = json!({"message":"Unauthorized","code":"UNAUTHORIZED"});
            Ok((Code::UNAUTHORIZED, Json(msg)).into_response())
        }
        Err(e) => Err(e),
        Ok(owner) => apply(auth, &tx, &owner.id, edit).await,
    };
    let commit = write && result.as_ref().is_ok_and(|r| r.status().is_success());
    auth.end(tx, commit).await?;
    result
}

async fn apply<H: Host>(
    auth: &H,
    db: &H::Db,
    user: &str,
    edit: Option<Edit<'_>>,
) -> AuthResult<Response> {
    let Some(Edit { id, name }) = edit else {
        let rows = metadata::public(auth, db, user).await?;
        let headers = [(axum::http::header::CACHE_CONTROL, "private, no-store")];
        return Ok((headers, Json(rows)).into_response());
    };
    if id.is_empty() {
        let msg = json!({"message":"Missing required parameter: id"});
        return Ok((Code::BAD_REQUEST, Json(msg)).into_response());
    }
    let request = match name {
        Some(n) if n.len() > 256 => return Err(bad()),
        Some(n) => Op::Rename(user, id, n),
        None => Op::Revoke(user, id),
    };
    // Foreign and absent IDs share one owner-scoped mutation and one error.
    if auth.write(db, request).await? != 1 {
        let msg = json!({"message":"Passkey not found","code":"PASSKEY_NOT_FOUND"});
        return Ok((Code::NOT_FOUND, Json(msg)).into_response());
    }
    if name.is_none() {
        return Ok(Json(json!({"status":true})).into_response());
    }
    let keys = metadata::public(auth, db, user).await?;
    let key = keys.into_iter().find(|k| k["id"] == id).ok_or_else(bad)?;
    Ok(Json(json!({"passkey":key})).into_response())
}

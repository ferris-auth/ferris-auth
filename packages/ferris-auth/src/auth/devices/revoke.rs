use super::*;
use crate::storage::Connection;
use axum::{body::Bytes, http::Uri};

#[derive(serde::Deserialize)]
struct Target {
    token: String,
}

async fn single(a: &Auth, tx: &Connection, s: &Session, data: &[u8]) -> AuthResult<(bool, bool)> {
    let token = zeroize::Zeroizing::new(
        serde_json::from_slice::<Target>(data)
            .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid request"))?
            .token,
    );
    let digest;
    let (key, by_id) = if let Some(id) = token.strip_prefix("sid.") {
        (id, true)
    } else {
        digest = cookie::digest(&token);
        (digest.as_str(), false)
    };
    let user = &s.user_id;
    let lookup = || Admin(Op::OwnedSession(user, key, by_id));
    let row = a
        .adapter
        .query(tx, lookup())
        .await
        .map_err(unavailable)?
        .next()
        .await
        .map_err(unavailable)?;
    let Some(row) = row else {
        return Ok((true, false));
    };
    let id = row.get::<String>(0).map_err(unavailable)?;
    a.adapter
        .execute(tx, Admin(Op::RevokeOwned(user, key, by_id)))
        .await
        .map_err(unavailable)?;
    let remains = a
        .adapter
        .query(tx, lookup())
        .await
        .map_err(unavailable)?
        .next()
        .await
        .map_err(unavailable)?
        .is_some();
    Ok((!remains, id == s.id))
}

pub(super) async fn revoke(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    uri: Uri,
    data: Bytes,
) -> AuthResult<Response> {
    let db = a.database.connect().map_err(unavailable)?;
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let s = server::current(&a, &tx, &h).await?.session;
    let user = &s.user_id;
    let (status, clear) = match uri.path() {
        "/revoke-sessions" => {
            a.adapter
                .execute(&tx, Admin(Op::RevokeUser(user)))
                .await
                .map_err(unavailable)?;
            (true, true)
        }
        "/revoke-other-sessions" => {
            let op = Op::RevokeActiveOthers(user, &s.id, now_millis());
            a.adapter
                .execute(&tx, Admin(op))
                .await
                .map_err(unavailable)?;
            (true, false)
        }
        _ => single(&a, &tx, &s, &data).await?,
    };
    if status {
        tx.commit().await
    } else {
        tx.rollback().await
    }
    .map_err(unavailable)?;
    let ok = Json(json!({"status":status}));
    Ok(if clear && status {
        cookie::with_session_cookie(ok, "", 0)
    } else {
        ok.into_response()
    })
}

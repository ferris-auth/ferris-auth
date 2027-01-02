use super::*;
use crate::adapters::Operation::Admin;
use auth_core::storage::admin::Op;
use axum::{
    Json,
    extract::State,
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use identity::denied;
use serde_json::json;

pub(super) fn routes() -> Router<Arc<Auth>> {
    Router::new()
        .route("/list-sessions", get(list))
        .route("/revoke-session", post(revoke))
        .route("/revoke-sessions", post(revoke))
        .route("/revoke-other-sessions", post(revoke))
}

async fn list(State(a): State<Arc<Auth>>, h: HeaderMap) -> AuthResult<Response> {
    let db = a.database.connect().map_err(unavailable)?;
    let tx = db.transaction().await.map_err(unavailable)?;
    let current = server::current(&a, &tx, &h).await?;
    let s = current.session;
    let created = chrono::DateTime::parse_from_rfc3339(&s.created_at)
        .map_err(unavailable)?
        .timestamp_millis();
    let now = now_millis();
    if !(0..86_400_000).contains(&(now - created)) {
        return Ok(errors::error(
            StatusCode::FORBIDDEN,
            "SESSION_NOT_FRESH",
            "Session is not fresh",
        ));
    }
    let teams = a.plugins.teams();
    let mut rows = a
        .adapter
        .query(&tx, Admin(Op::Sessions(&s.user_id, teams)))
        .await
        .map_err(unavailable)?;
    let mut out = vec![];
    while let Some(row) = rows.next().await.map_err(unavailable)? {
        if row.get::<i64>(4).map_err(unavailable)? <= now {
            continue;
        }
        let mut item = admin::routes::read::session_row(row, teams).map_err(unavailable)?;
        // Session cookies and stored digests never leave the issuer.
        item["token"] = json!(format!("sid.{}", item["id"].as_str().ok_or_else(denied)?));
        out.push(item);
    }
    drop(rows);
    tx.commit().await.map_err(unavailable)?;
    Ok(Json(out).into_response())
}

mod revoke;
use revoke::revoke;

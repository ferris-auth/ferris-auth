//! Only the versioned standalone SQLite session layout can reach this router.
use super::*;
use crate::{adapters::Operation, plugins::organization::user_organizations};
use auth_core::storage::system::Op;
use libsql::TransactionBehavior;
mod current;
use current::Current;
mod selector;
use selector::choose;

const LIST: &str = "/organization/list";
const ACTIVE: &str = "/organization/set-active";

pub(super) fn matches(path: &str) -> bool {
    matches!(path, LIST | ACTIVE)
}

pub(super) async fn dispatch(auth: &Auth, request: Request) -> AuthResult<Response> {
    let (parts, body) = request.into_parts();
    let listing = parts.uri.path() == LIST;
    let input = if listing {
        Value::Null
    } else {
        let invalid = || (StatusCode::BAD_REQUEST, "Invalid request");
        let bytes = axum::body::to_bytes(body, 4096)
            .await
            .map_err(|_| invalid())?;
        let value: Value = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
        if !value.is_object() {
            return Err(invalid());
        }
        value
    };
    let db = auth.database.connect().map_err(unavailable)?;
    let behavior = if listing {
        TransactionBehavior::ReadOnly
    } else {
        TransactionBehavior::Immediate
    };
    let tx = db
        .transaction_with_behavior(behavior)
        .await
        .map_err(unavailable)?;
    let current = Current::read(auth, &tx, &parts.headers)
        .await?
        .ok_or_else(identity::denied)?;
    let orgs = user_organizations(auth.adapter, &tx, &current.user)
        .await
        .map_err(|error| unavailable(error.code))?;
    if listing {
        tx.commit().await.map_err(unavailable)?;
        return Ok(Json(orgs).into_response());
    }
    let target = match choose(&input, &orgs, current.organization.as_deref()) {
        Ok(value) => value,
        Err(error) => {
            tx.rollback().await.map_err(unavailable)?;
            return Ok(api_error(error));
        }
    };
    let id = target["id"].as_str();
    if id != current.organization.as_deref() {
        let op = Op::ChangeSelection {
            session: &current.id,
            user: &current.user,
            target: id,
            at: now_millis(),
        };
        if auth
            .adapter
            .execute(&tx, Operation::System(op))
            .await
            .map_err(unavailable)?
            != 1
        {
            return Err(identity::denied());
        }
        let updated = Current::read(auth, &tx, &parts.headers)
            .await?
            .filter(|s| s.id == current.id && s.user == current.user)
            .ok_or_else(identity::denied)?;
        if updated.organization.as_deref() != id {
            return Err(identity::denied());
        }
    }
    tx.commit().await.map_err(unavailable)?;
    let max_age = (current.expires.saturating_sub(now_millis()) / 1000).max(0);
    let token = cookie::session_token(&parts.headers).ok_or_else(identity::denied)?;
    Ok(cookie::with_session_cookie(Json(target), token, max_age))
}

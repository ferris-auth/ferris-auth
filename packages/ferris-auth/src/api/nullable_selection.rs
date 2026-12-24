//! Only the versioned standalone SQLite session layout can reach this router.
use super::*;
use crate::plugins::organization::user_organizations;
use libsql::TransactionBehavior;
mod current;
mod delete;
use current::Current;
mod selector;
use selector::choose;

const LIST: &str = "/organization/list";
const ACTIVE: &str = "/organization/set-active";
const DELETE: &str = "/organization/delete";

pub(super) fn matches(path: &str) -> bool {
    matches!(path, LIST | ACTIVE | DELETE)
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
    if parts.uri.path() == DELETE {
        return delete::respond(auth, tx, current, &parts.headers, &input).await;
    }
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
            let denied_id = error.code == "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION"
                && input["organizationId"]
                    .as_str()
                    .is_some_and(|id| !id.is_empty());
            if denied_id && current.organization.is_some() {
                current.change(auth, &tx, &parts.headers, None).await?;
                tx.commit().await.map_err(unavailable)?;
            } else {
                tx.rollback().await.map_err(unavailable)?;
            }
            return Ok(api_error(error));
        }
    };
    let id = target["id"].as_str();
    if id.is_none() && current.organization.is_none() {
        tx.commit().await.map_err(unavailable)?;
        return Ok(Json(target).into_response());
    }
    if id != current.organization.as_deref() {
        current.change(auth, &tx, &parts.headers, id).await?;
    }
    tx.commit().await.map_err(unavailable)?;
    let max_age = (current.expires.saturating_sub(now_millis()) / 1000).max(0);
    let token = cookie::session_token(&parts.headers).ok_or_else(identity::denied)?;
    Ok(cookie::with_session_cookie(Json(target), token, max_age))
}

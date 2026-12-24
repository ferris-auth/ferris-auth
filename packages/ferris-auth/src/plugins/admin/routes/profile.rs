use super::*;
#[path = "profile/username.rs"]
mod username;
use crate::adapters::Operation::Admin;
use auth_core::storage::admin::{Field, Op, Plan};

pub(super) fn missing() -> Response {
    error(S::NOT_FOUND, "USER_NOT_FOUND", "User not found")
}

pub(super) async fn find(a: &Auth, c: &Connection, id: &str) -> AuthResult<Option<Value>> {
    let plan = Plan {
        filter: Some((Field::Id, false, id.to_owned())),
        limit: 1,
        ..Plan::default()
    };
    read::fetch(a.adapter, c, plan, true).await.map_err(unavailable)
}

pub(super) async fn update(
    a: &Auth,
    c: &Connection,
    actor: &crate::auth::User,
    input: Value,
) -> AuthResult<Response> {
    if actor.role != "superadmin" {
        return Ok(error(
            S::FORBIDDEN,
            "YOU_ARE_NOT_ALLOWED_TO_UPDATE_USERS",
            "You are not allowed to update users",
        ));
    }
    let invalid = || error(S::BAD_REQUEST, "VALIDATION_ERROR", "Invalid request");
    let (Some(id), Some(data)) = (input["userId"].as_str(), input["data"].as_object()) else {
        return Ok(invalid());
    };
    if data.is_empty() {
        return Ok(error(S::BAD_REQUEST, "NO_DATA_TO_UPDATE", "No data to update"));
    }
    if data.contains_key("password") {
        return Ok(error(
            S::BAD_REQUEST,
            "PASSWORD_CANNOT_BE_UPDATED_VIA_UPDATE_USER",
            "Password cannot be updated through update-user. Use the set-user-password endpoint instead",
        ));
    }
    if data.contains_key("id") {
        return Ok(error(
            S::BAD_REQUEST,
            "USER_ID_CANNOT_BE_UPDATED",
            "User id cannot be updated",
        ));
    }
    if data.keys().any(|k| {
        !(matches!(k.as_str(), "name" | "image")
            || (!a.managed && matches!(k.as_str(), "username" | "displayUsername")))
    }) {
        return Ok(invalid());
    }
    let Some(old) = find(a, c, id).await? else {
        return Ok(missing());
    };
    let name = data.get("name").unwrap_or(&old["name"]).as_str();
    let Some(name) =
        name.filter(|n| !n.trim().is_empty() && n.len() <= 256 && !n.chars().any(char::is_control))
    else {
        return Ok(invalid());
    };
    let image = match data.get("image") {
        Some(Value::Null) => None,
        Some(Value::String(url))
            if url.len() <= 2048
                && webauthn_rs::prelude::Url::parse(url).is_ok_and(|v| {
                    v.scheme() == "https" && v.username().is_empty() && v.password().is_none()
                }) =>
        {
            Some(url.as_str())
        }
        None => old["image"].as_str(),
        _ => return Ok(invalid()),
    };
    if data.keys().any(|k| matches!(k.as_str(), "username" | "displayUsername")) {
        if let Some(error) = username::update(a, c, id, &old, data).await? {
            return Ok(error);
        }
    }
    let op = Admin(Op::Profile(id, name, image, crate::auth::now_millis()));
    if a.adapter.execute(c, op).await.map_err(unavailable)? != 1 {
        return Ok(missing());
    }
    Ok(match find(a, c, id).await? {
        Some(user) => Json(user).into_response(),
        None => missing(),
    })
}

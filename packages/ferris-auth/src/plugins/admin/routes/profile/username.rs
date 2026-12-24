use super::*;
use auth_core::storage::admin::actions::Action;
use serde_json::Map;

pub(super) async fn update(
    auth: &Auth,
    db: &Connection,
    id: &str,
    old: &Value,
    data: &Map<String, Value>,
) -> AuthResult<Option<Response>> {
    let invalid = || error(S::BAD_REQUEST, "VALIDATION_ERROR", "Invalid request");
    let mut username = None;
    if let Some(input) = data.get("username") {
        let Some(input) = input.as_str() else {
            return Ok(Some(invalid()));
        };
        let name = match crate::auth::sign_in::input::validate(input) {
            Ok(name) => name,
            Err(mut response) => {
                *response.status_mut() = S::BAD_REQUEST;
                return Ok(Some(response));
            }
        };
        let plan = Plan {
            filter: Some((Field::Username, false, name.clone())),
            limit: 1,
            ..Plan::default()
        };
        if read::fetch(auth.adapter, db, plan, true)
            .await
            .map_err(unavailable)?
            .is_some_and(|prior| prior["id"] != id)
        {
            return Ok(Some(error(
                S::BAD_REQUEST,
                "USERNAME_IS_ALREADY_TAKEN",
                "Username is already taken. Please try another.",
            )));
        }
        username = Some(name);
    }
    let display = match data.get("displayUsername") {
        None => old["displayUsername"].as_str(),
        Some(v) => {
            let Some(display) = v.as_str().filter(|s| {
                !s.trim().is_empty() && s.len() <= 256 && !s.chars().any(char::is_control)
            }) else {
                return Ok(Some(invalid()));
            };
            Some(display)
        }
    };
    let name = username.as_deref().or_else(|| old["username"].as_str());
    let op = Admin(Op::Action(Action::Username(id, name, display)));
    if auth.adapter.execute(db, op).await.map_err(unavailable)? != 1 {
        return Ok(Some(missing()));
    }
    Ok(None)
}

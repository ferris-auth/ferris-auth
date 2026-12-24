use super::*;
use crate::adapters::Operation::Admin;
use auth_core::storage::admin::{Field, Op, Plan};

/// Default ban duration in seconds for standalone admin routes.
/// Install with `axum::Extension`. Zero preserves indefinite bans.
#[derive(Clone, Copy, Debug, Default)]
pub struct AdminDefaultBanDuration(pub u32);

/// Standalone default ban reason, installed with `axum::Extension`.
/// An empty value retains the built-in reason.
#[derive(Clone, Debug)]
pub struct AdminDefaultBanReason(pub String);

pub(super) struct BanDefaults<'a> {
    pub duration: AdminDefaultBanDuration,
    pub reason: Option<&'a str>,
}

pub(super) async fn update(
    auth: &Auth,
    tx: &Connection,
    actor: &crate::auth::User,
    path: &str,
    body: Value,
    defaults: BanDefaults<'_>,
) -> AuthResult<Response> {
    let roles = path == "/admin/set-role";
    if actor.role != "superadmin" {
        let (code, msg) = if roles {
            (
                "YOU_ARE_NOT_ALLOWED_TO_CHANGE_USERS_ROLE",
                "You are not allowed to change users role",
            )
        } else {
            (
                "YOU_ARE_NOT_ALLOWED_TO_BAN_USERS",
                "You are not allowed to ban users",
            )
        };
        return Ok(error(S::FORBIDDEN, code, msg));
    }
    let invalid = || error(S::BAD_REQUEST, "VALIDATION_ERROR", "Invalid request");
    let Some(id) = body["userId"].as_str().filter(|s| !s.is_empty()) else {
        return Ok(invalid());
    };
    let now = crate::auth::now_millis();
    let ban = path == "/admin/ban-user";
    if id == actor.id && ban {
        return Ok(error(
            S::BAD_REQUEST,
            "YOU_CANNOT_BAN_YOURSELF",
            "You cannot ban yourself",
        ));
    }
    let op = if roles {
        if id == actor.id {
            return Ok(invalid());
        }
        let Some(role @ ("admin" | "user" | "superadmin")) = body["role"].as_str() else {
            return Ok(error(
                S::BAD_REQUEST,
                "YOU_ARE_NOT_ALLOWED_TO_SET_NON_EXISTENT_VALUE",
                "You are not allowed to set a non-existent role value",
            ));
        };
        Op::SetRole(id, role, now)
    } else if ban {
        let fallback = defaults
            .reason
            .filter(|s| auth.managed.is_none() && !s.is_empty())
            .unwrap_or("No reason");
        let reason = match body.get("banReason") {
            None => fallback,
            Some(Value::String(s)) if s.is_empty() => fallback,
            Some(Value::String(s)) => s,
            _ => return Ok(invalid()),
        };
        let Some(seconds) = body
            .get("banExpiresIn")
            .map(Value::as_i64)
            .unwrap_or(Some(0))
        else {
            return Ok(invalid());
        };
        let seconds = if seconds == 0 && auth.managed.is_none() {
            i64::from(defaults.duration.0)
        } else {
            seconds
        };
        if !(0..=253402300799 - now / 1000).contains(&seconds) {
            return Ok(invalid());
        }
        let until = (seconds != 0).then_some(now + seconds * 1000);
        Op::Ban(id, Some(reason), until, now)
    } else {
        Op::Ban(id, None, None, now)
    };
    let not_found = || error(S::NOT_FOUND, "USER_NOT_FOUND", "User not found");
    if auth
        .adapter
        .execute(tx, Admin(op))
        .await
        .map_err(unavailable)?
        != 1
    {
        return Ok(not_found());
    }
    if roles || ban {
        auth.adapter
            .execute(tx, Admin(Op::RevokeUser(id)))
            .await
            .map_err(unavailable)?;
    }
    let plan = Plan {
        filter: Some((Field::Id, false, id.to_owned())),
        limit: 1,
        ..Plan::default()
    };
    let Some(user) = read::fetch(auth.adapter, tx, plan, true)
        .await
        .map_err(unavailable)?
    else {
        return Ok(not_found());
    };
    Ok(Json(json!({"user":user})).into_response())
}

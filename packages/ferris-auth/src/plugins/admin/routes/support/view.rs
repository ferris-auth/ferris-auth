use super::*;
use crate::auth::{User, read_user};
use uuid::Uuid;

async fn eligible(auth: &Auth, db: &Connection, id: &str, org: &str) -> AuthResult<Option<User>> {
    let Some(user) = auth
        .adapter
        .one(db, Operation::ById(false, id, now_millis()), read_user)
        .await
        .map_err(unavailable)?
    else {
        return Ok(None);
    };
    if user.role != "user" || user.banned || user.two_factor_enabled {
        return Ok(None);
    }
    let member = auth
        .adapter
        .query(db, action(Action::Member(id, org)))
        .await
        .map_err(unavailable)?
        .next()
        .await
        .map_err(unavailable)?;
    Ok(member.map(|_| user))
}

pub(super) async fn start(
    auth: &Auth,
    db: &Connection,
    current: SessionResponse,
    target: &str,
    original: &str,
) -> Reply {
    let org = &current.session.active_organization_id;
    let Some(user) = eligible(auth, db, target, org).await? else {
        return Ok(error(S::NOT_FOUND, "USER_NOT_FOUND", "User not found"));
    };
    let child = cookie::random_token();
    let hash = pair::key(&child, original);
    let now = now_millis();
    let expires = current.session.expires_at.min(now + 3600000);
    if expires <= now {
        return Ok(S::UNAUTHORIZED.into_response());
    }
    let op = Action::Start {
        id: &Uuid::now_v7().to_string(),
        token: &hash,
        actor: &current.user.id,
        target: &user.id,
        org,
        now,
        expires,
    };
    if auth
        .adapter
        .execute(db, action(op))
        .await
        .map_err(unavailable)?
        != 1
    {
        return Ok(S::FORBIDDEN.into_response());
    }
    let Some(body) = fetch(auth, db, &current, &hash).await? else {
        return Ok(S::FORBIDDEN.into_response());
    };
    Ok(pair::backup(
        cookie::with_session_cookie(Json(body), &child, -1),
        original,
    ))
}

pub(super) async fn fetch(
    auth: &Auth,
    db: &Connection,
    admin: &SessionResponse,
    hash: &str,
) -> AuthResult<Option<Value>> {
    let org = &admin.session.active_organization_id;
    let op = Action::View(hash, &admin.user.id, org, now_millis());
    let Some(row) = auth
        .adapter
        .query(db, action(op))
        .await
        .map_err(unavailable)?
        .next()
        .await
        .map_err(unavailable)?
    else {
        return Ok(None);
    };
    let mut session = read::session_row(row, false).map_err(unavailable)?;
    let id = session["userId"]
        .as_str()
        .ok_or_else(|| unavailable("missing id"))?;
    let Some(user) = eligible(auth, db, id, org).await? else {
        return Ok(None);
    };
    if auth.plugins.teams() {
        session["activeTeamId"] = Value::Null
    }
    Ok(Some(json!({"session":session,"user":user})))
}

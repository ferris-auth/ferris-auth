use super::*;

fn parts(h: &HeaderMap) -> impl Iterator<Item = (&str, &str)> {
    h.get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|v| v.trim().split_once('='))
}
pub(in crate::auth) fn present(h: &HeaderMap) -> bool {
    parts(h).any(|(k, _)| k == BACKUP)
}
pub(super) fn value<'a>(h: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let mut values = parts(h).filter(|(k, _)| *k == name);
    let (_, v) = values.next()?;
    (values.next().is_none()
        && v.len() == 43
        && v.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')))
    .then_some(v)
}
pub(super) fn key(child: &str, original: &str) -> String {
    cookie::digest(&format!("support:{child}:{original}"))
}
pub(super) fn backup(mut res: Response, secret: &str) -> Response {
    let age = if secret.is_empty() { " Max-Age=0;" } else { "" };
    let line = format!("{BACKUP}={secret}; Path=/;{age} Secure; HttpOnly; SameSite=Strict");
    res.headers_mut()
        .append(header::SET_COOKIE, line.parse().unwrap());
    res
}
pub(super) fn clear(r: impl IntoResponse) -> Response {
    backup(cookie::with_session_cookie(r, "", 0), "")
}

pub(super) async fn lookup<'a>(
    auth: &Auth,
    db: &Connection,
    h: &'a HeaderMap,
) -> AuthResult<Option<(&'a str, String, SessionResponse, Value)>> {
    let (Some(child), Some(parent)) = (value(h, cookie::COOKIE), value(h, BACKUP)) else {
        return Ok(None);
    };
    let mut headers = HeaderMap::new();
    headers.insert(
        header::COOKIE,
        format!("{}={parent}", cookie::COOKIE).parse().unwrap(),
    );
    let Some(actor) = session::lookup_on(db, &headers, auth).await? else {
        return Ok(None);
    };
    if actor.user.role != "superadmin" {
        return Ok(None);
    }
    let hash = key(child, parent);
    let body = view::fetch(auth, db, &actor, &hash).await?;
    Ok(body.map(|v| (parent, hash, actor, v)))
}

pub(super) async fn end(auth: &Auth, h: &HeaderMap, logout: bool) -> Reply {
    let db = auth.database.connect().map_err(unavailable)?;
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let Some((parent, hash, actor, _)) = lookup(auth, &tx, h).await? else {
        tx.rollback().await.map_err(unavailable)?;
        return Ok(clear(S::UNAUTHORIZED));
    };
    let count = auth
        .adapter
        .execute(&tx, Operation::Logout(&hash))
        .await
        .map_err(unavailable)?;
    if count != 1 {
        tx.rollback().await.map_err(unavailable)?;
        return Ok(clear(S::UNAUTHORIZED));
    }
    let result = if logout {
        auth.adapter
            .execute(&tx, Operation::Logout(&cookie::digest(parent)))
            .await
            .map_err(unavailable)?;
        clear(Json(json!({"success":true})))
    } else {
        backup(cookie::with_session_cookie(Json(actor), parent, -1), "")
    };
    tx.commit().await.map_err(unavailable)?;
    Ok(result)
}

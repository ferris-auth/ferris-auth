use super::*;
use crate::auth::{
    cookie::{session_digest, with_session_cookie},
    issue::create_session_on,
    sign_in::input::Options,
};
use crate::storage::Transaction;
use axum::response::{IntoResponse, Response};
use cookie::*;
mod cookie;
mod record;
mod start;

pub(super) struct Ticket {
    pub(super) id: String,
    key: String,
    user: String,
    pub(super) expires: i64,
    transient: bool,
    credential: String,
}

pub(super) fn clear(h: &HeaderMap, r: &mut Response) {
    expire(h, r, LOGIN);
    expire(h, r, DEVICE);
}

async fn live(a: &Auth, tx: &Connection, uid: &str) -> AuthResult<User> {
    let op = Operation::ById(false, uid, now_millis());
    let user = a
        .adapter
        .one(tx, op, crate::auth::read_user)
        .await
        .map_err(unavailable)?
        .filter(|u| u.two_factor_enabled)
        .ok_or_else(denied)?;
    load::record(a, tx, uid, now_millis(), None).await?;
    Ok(user)
}

pub(super) async fn pending(
    a: &Auth,
    tx: &Connection,
    h: &HeaderMap,
    cfg: &TwoFactorOptions,
) -> AuthResult<Option<(User, Ticket)>> {
    let Some(ticket) = record::find(a, tx, cfg, h, LOGIN).await? else {
        return Ok(None);
    };
    let user = live(a, tx, &ticket.user).await?;
    Ok(Some((user, ticket)))
}

pub(super) async fn complete(
    a: &Auth,
    tx: Transaction,
    h: &HeaderMap,
    cfg: &TwoFactorOptions,
    user: User,
    ticket: Ticket,
    trust: bool,
) -> AuthResult<Response> {
    record::take(a, &tx, &ticket).await?;
    let remember = trust && cfg.trust;
    let cookie = if remember {
        Some(record::mint(a, &tx, cfg, &user.id, &ticket.credential, DEVICE, false).await?)
    } else {
        None
    };
    let opts = Options {
        callback: None,
        transient: ticket.transient,
    };
    let body = Json(json!({"user":user})).into_response();
    let mut r = create_session_on(&tx, h, user, a, opts).await?;
    *r.body_mut() = body.into_body();
    expire(h, &mut r, LOGIN);
    if let Some(cookie) = cookie {
        append(&mut r, cookie);
    }
    tx.commit().await.map_err(unavailable)?;
    Ok(r)
}

pub(super) async fn check(
    a: &Auth,
    h: &HeaderMap,
    cfg: &TwoFactorOptions,
    i: Confirm,
    backup: bool,
) -> AuthResult<Response> {
    let tx = access::begin(a).await?;
    let Some((user, ticket)) = pending(a, &tx, h, cfg).await? else {
        return Ok(otp::invalid_session());
    };
    let valid = if backup {
        matches!(i.code.len(), 11 | 43)
    } else {
        i.code.len() == 6
    };
    let code = if valid { &i.code } else { "" };
    if !verify::check_on(a, &tx, &user.id, code, None).await? {
        tx.commit().await.map_err(unavailable)?;
        let (name, msg) = if backup {
            ("INVALID_BACKUP_CODE", "Invalid backup code")
        } else {
            ("INVALID_CODE", "Invalid code")
        };
        return Ok(crate::auth::errors::error(Code::UNAUTHORIZED, name, msg));
    }
    complete(a, tx, h, cfg, user, ticket, i.trust).await
}

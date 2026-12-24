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
    mut user: User,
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
    crate::auth::issue::ban::clear(a, &tx, &mut user).await?;
    let body = Json(json!({"user":user})).into_response();
    let mut r = create_session_on(&tx, h, user, a, opts).await?;
    *r.body_mut() = body.into_body();
    expire(h, &mut r, LOGIN);
    if let Some(cookie) = cookie {
        append(&mut r, cookie);
    }
    tx.commit().await.map_err(unavailable)?;
    r.extensions_mut()
        .insert(crate::plugins::last_login_method::CompletedUsernameMfa);
    Ok(r)
}

pub(super) async fn check(
    a: &Auth,
    h: &HeaderMap,
    cfg: &TwoFactorOptions,
    proof: proof::Proof<'_>,
) -> AuthResult<Response> {
    let tx = access::begin(a).await?;
    let Some((user, ticket)) = pending(a, &tx, h, cfg).await? else {
        return Ok(otp::invalid_session());
    };
    if !verify::check_on(a, &tx, &user.id, proof.code, None)
        .await?
        .accepted()
    {
        tx.commit().await.map_err(unavailable)?;
        return Ok(proof.invalid());
    }
    if proof.suppress {
        // A successful proof consumes both the code and the pending login.
        // No credential, session or trusted device can be issued in this path.
        record::take(a, &tx, &ticket).await?;
        tx.commit().await.map_err(unavailable)?;
        let mut r = Json(json!({"user":user})).into_response();
        expire(h, &mut r, LOGIN);
        return Ok(r);
    }
    complete(a, tx, h, cfg, user, ticket, proof.trust).await
}

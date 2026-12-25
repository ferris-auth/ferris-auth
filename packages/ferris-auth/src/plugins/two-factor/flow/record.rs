use super::*;
use auth_core::storage::factors::Challenge::*;
use axum::http::HeaderValue;
use ring::hmac;

pub(super) async fn mint(
    a: &Auth,
    tx: &Connection,
    cfg: &TwoFactorOptions,
    user: &str,
    credential: &str,
    name: &str,
    transient: bool,
) -> AuthResult<HeaderValue> {
    let mac = cfg.login.as_ref().ok_or_else(denied)?;
    let ttl = if name == DEVICE { 2592000 } else { 600 };
    let now = now_millis();
    let expires = now + ttl * 1000;
    let id = id();
    let key = format!("2fa-flow-{user}!{name}!{id}");
    let token = Zeroizing::new(random_token());
    let input = Zeroizing::new(format!(
        "{key}:{credential}:{expires}:{transient}:{}",
        token.as_str()
    ));
    let tag = hmac::sign(mac, input.as_bytes());
    let value = json!((user, transient, tag.as_ref())).to_string();
    a.adapter
        .execute(tx, Operation::Factors(Op::Otp(Prune(&key, now))))
        .await
        .map_err(unavailable)?;
    verify::once(
        a,
        tx,
        Op::Otp(Put {
            id: &id,
            key: &key,
            value: &value,
            expires,
            now,
        }),
    )
    .await?;
    Ok(set(name, &format!("{id}.{}", token.as_str()), ttl))
}

pub(super) async fn find(
    a: &Auth,
    tx: &Connection,
    cfg: &TwoFactorOptions,
    h: &HeaderMap,
    name: &str,
) -> AuthResult<Option<Ticket>> {
    let Some((id, token)) = read(h, name) else {
        return Ok(None);
    };
    let Some(mac) = cfg.login.as_ref() else {
        return Ok(None);
    };
    let op = Operation::Factors(Op::Otp(Find(id)));
    let row = a
        .adapter
        .one(tx, op, |r| {
            Ok((r.text("identifier")?, r.text("value")?, r.ms("expiresAt")?))
        })
        .await
        .map_err(unavailable)?;
    let Some((key, value, expires)) = row else {
        return Ok(None);
    };
    let (uid, transient, tag): (String, bool, Vec<u8>) =
        serde_json::from_str(&value).map_err(unavailable)?;
    if expires <= now_millis() || key != format!("2fa-flow-{uid}!{name}!{id}") {
        return Ok(None);
    }
    let Some(credential) = a.adapter.credential(tx, &uid).await.map_err(unavailable)? else {
        return Ok(None);
    };
    let credential = digest(&credential);
    let input = Zeroizing::new(format!("{key}:{credential}:{expires}:{transient}:{token}"));
    if hmac::verify(mac, input.as_bytes(), &tag).is_err() {
        return Ok(None);
    }
    Ok(Some(Ticket {
        user: uid,
        id: id.into(),
        key,
        expires,
        transient,
        credential,
    }))
}

pub(super) async fn take(a: &Auth, tx: &Connection, ticket: &Ticket) -> AuthResult<()> {
    let op = Operation::Factors(Op::Otp(Take(&ticket.key)));
    let row = a
        .adapter
        .one(tx, op, |r| {
            Ok((r.text("id")?, r.text("value")?, r.ms("expiresAt")?))
        })
        .await
        .map_err(unavailable)?;
    if !row.is_some_and(|(id, _, expires)| id == ticket.id && expires > now_millis()) {
        return Err(denied());
    }
    Ok(())
}

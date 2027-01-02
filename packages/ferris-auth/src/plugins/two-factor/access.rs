use super::*;
use crate::auth::session::lookup_on;
use crate::storage::Transaction;

pub(super) async fn begin(a: &Auth) -> AuthResult<Transaction> {
    let db = a.database.connect().map_err(unavailable)?;
    db.transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)
}

// Keep the legacy /setup contract independent of the standalone API.
pub(in crate::auth::identity) async fn setup(
    a: &Auth,
    h: &HeaderMap,
    password: String,
) -> AuthResult<(Transaction, SessionResponse)> {
    match checked(a, h, password).await {
        Err((Code::BAD_REQUEST, _)) => Err(denied()),
        other => other,
    }
}

// Keep password work outside the write transaction, then require the same
// credential and a still-eligible session during the sensitive operation.
pub(in crate::auth::identity) async fn checked(
    a: &Auth,
    h: &HeaderMap,
    password: String,
) -> AuthResult<(Transaction, SessionResponse)> {
    let password = Zeroizing::new(password);
    let s = current(a, h).await?;
    let user = &s.user.id;
    let db = a.database.connect().map_err(unavailable)?;
    let hash = a
        .adapter
        .credential(&db, user)
        .await
        .map_err(unavailable)?
        .ok_or_else(denied)?;
    let hash = Zeroizing::new(hash);
    let guard = crate::auth::sign_in::admit(a)?;
    let (hash, mut guard) = tokio::task::spawn_blocking(move || {
        if !crate::auth::credentials::verify_password(&password, Some(&hash)) {
            return Err((Code::BAD_REQUEST, "Invalid password"));
        }
        Ok((hash, guard))
    })
    .await
    .map_err(unavailable)??;
    guard.1 = 0;
    drop(guard);
    let tx = begin(a).await?;
    let fresh = lookup_on(&tx, h, a).await?.ok_or_else(denied)?;
    if fresh.session.id != s.session.id
        || &fresh.user.id != user
        || a.adapter
            .credential(&*tx, user)
            .await
            .map_err(unavailable)?
            .map(Zeroizing::new)
            .as_ref()
            != Some(&hash)
    {
        return Err(denied());
    }
    Ok((tx, fresh))
}

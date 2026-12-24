use super::*;
use auth_core::storage::admin::Op;

pub(super) async fn expire(
    auth: &super::super::Auth,
    tx: &Connection,
    user: &mut User,
) -> AuthResult<()> {
    if auth.managed.is_some() || !auth.plugins.has("admin") || !user.banned {
        return Ok(());
    }
    // Recheck persisted expiry inside the session-issuance transaction.
    let op = Operation::Admin(Op::ClearExpiredBan(&user.id, now_millis()));
    if auth.adapter.execute(tx, op).await.map_err(unavailable)? != 1 {
        return Err(super::super::identity::denied());
    }
    user.banned = false;
    user.ban_reason = None;
    user.ban_expires = None;
    Ok(())
}

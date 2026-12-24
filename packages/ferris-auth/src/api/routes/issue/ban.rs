use super::*;

pub(in crate::auth) async fn clear(
    auth: &super::super::Auth,
    tx: &Connection,
    user: &mut User,
) -> AuthResult<()> {
    if auth.managed || !user.banned {
        return Ok(());
    }
    let now = now_millis();
    let op = auth_core::storage::system::Op::ClearExpiredBan(&user.id, now);
    // The conditional update refuses to clear a renewed or permanent ban.
    if auth
        .adapter
        .execute(tx, Operation::System(op))
        .await
        .map_err(unavailable)?
        != 1
    {
        return Err(super::super::identity::denied());
    }
    user.banned = false;
    user.ban_reason = None;
    user.ban_expires = None;
    user.updated_at = super::super::users::timestamp(now);
    Ok(())
}

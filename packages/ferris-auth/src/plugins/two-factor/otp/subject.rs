use super::*;

pub(super) struct Subject {
    pub(super) user: User,
    pub(super) expires: i64,
    pub(super) key: String,
    pub(super) ticket: Option<flow::Ticket>,
}

// An active session always takes precedence over a pending challenge.
// Pending OTPs are scoped to the challenge, never to a user-supplied ID.
pub(super) async fn eligible(
    a: &Auth,
    tx: &Connection,
    h: &HeaderMap,
    cfg: &TwoFactorOptions,
) -> AuthResult<Option<Subject>> {
    if let Some(s) = lookup_on(tx, h, a).await? {
        if !s.user.two_factor_enabled {
            return Ok(None);
        }
        load::record(a, tx, &s.user.id, now_millis(), None).await?;
        return Ok(Some(Subject {
            key: format!("2fa-otp-{}!{}", s.user.id, s.session.id),
            user: s.user,
            expires: s.session.expires_at,
            ticket: None,
        }));
    }
    let Some((user, ticket)) = flow::pending(a, tx, h, cfg).await? else {
        return Ok(None);
    };
    Ok(Some(Subject {
        key: format!("2fa-otp-{}!login!{}", user.id, ticket.id),
        user,
        expires: ticket.expires,
        ticket: Some(ticket),
    }))
}

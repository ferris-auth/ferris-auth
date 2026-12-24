use super::*;
use crate::{
    adapters::Operation,
    auth::{User, errors::error, now_millis, read_user},
    storage::Connection,
};

fn standalone_admin(auth: &Auth) -> bool {
    auth.managed.is_none() && auth.plugins.has("admin")
}

pub(super) async fn credential(
    auth: &Auth,
    connection: &Connection,
    username: &str,
) -> AuthResult<Option<(Option<String>, User)>> {
    let operation = if standalone_admin(auth) {
        Operation::StandaloneAdminLogin(username)
    } else {
        Operation::Login(auth.managed.is_some(), username, now_millis())
    };
    auth.adapter.one(connection, operation, |row| {
        let user = read_user(row)?;
        Ok((row.optional_text("password")?, user))
    }).await.map_err(unavailable)
}

pub(super) fn denial(auth: &Auth, user: &User) -> Option<Response> {
    if !standalone_admin(auth) || !user.banned {
        return None;
    }
    let expired = user.ban_expires.as_deref()
        .and_then(|expiry| chrono::DateTime::parse_from_rfc3339(expiry).ok())
        .is_some_and(|expiry| expiry.timestamp_millis() < now_millis());
    (!expired).then(|| error(
        StatusCode::FORBIDDEN,
        "BANNED_USER",
        "You have been banned from this application. Please contact support if you believe this is an error.",
    ))
}

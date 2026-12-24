use super::*;

pub(super) fn deny(auth: &Auth, user: &User) -> Option<Response> {
    if auth.managed || !user.banned {
        return None;
    }
    let expired = user
        .ban_expires
        .as_deref()
        .and_then(|date| chrono::DateTime::parse_from_rfc3339(date).ok())
        .is_some_and(|date| date.timestamp_millis() <= super::super::now_millis());
    (!expired).then(|| {
        super::super::errors::error(
            StatusCode::FORBIDDEN,
            "BANNED_USER",
            "You have been banned from this application. Please contact support if you believe this is an error.",
        )
    })
}

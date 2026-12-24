use super::ApiError;
use crate::auth::{admin::routes::support::BACKUP, cookie::COOKIE};
use axum::http::{HeaderMap, header};

pub(super) fn presented_key(headers: &HeaderMap) -> Result<Option<&str>, ApiError> {
    let mut keys = headers.get_all("x-api-key").iter();
    let Some(first) = keys.next() else {
        return Ok(None);
    };
    let invalid = || ApiError {
        status: 403,
        code: "INVALID_API_KEY",
    };
    if keys.next().is_some()
        || headers.contains_key(header::AUTHORIZATION)
        || has_session_cookie(headers)
    {
        return Err(invalid());
    }
    let key = first.to_str().map_err(|_| invalid())?;
    if key.len() != 64
        || !key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(invalid());
    }
    Ok(Some(key))
}

fn has_session_cookie(headers: &HeaderMap) -> bool {
    headers
        .get_all(header::COOKIE)
        .iter()
        .flat_map(|value| value.as_bytes().split(|b| *b == b';'))
        .filter_map(|part| part.split(|b| *b == b'=').next())
        .map(|name| name.trim_ascii())
        .any(|name| name == COOKIE.as_bytes() || name == BACKUP.as_bytes())
}

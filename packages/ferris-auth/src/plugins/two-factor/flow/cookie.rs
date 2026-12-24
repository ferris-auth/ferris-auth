use super::*;
use axum::http::{HeaderValue, header};

pub(super) const LOGIN: &str = "__Host-better-auth.two_factor";
pub(super) const DEVICE: &str = "__Host-better-auth.trust_device";

pub(super) fn read<'a>(h: &'a HeaderMap, name: &str) -> Option<(&'a str, &'a str)> {
    let mut found = h
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|s| s.split(';'))
        .filter_map(|s| s.trim().split_once('='))
        .filter(|(k, _)| *k == name);
    let (id, token) = found.next()?.1.split_once('.')?;
    if found.next().is_some()
        || Uuid::parse_str(id).ok()?.to_string() != id
        || token.len() != 43
        || !token
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    {
        return None;
    }
    Some((id, token))
}

pub(super) fn set(name: &str, value: &str, seconds: i64) -> HeaderValue {
    HeaderValue::from_str(&format!(
        "{name}={value}; Max-Age={seconds}; Path=/; HttpOnly; Secure; SameSite=Strict"
    ))
    .expect("fixed name and generated cookie")
}

pub(super) fn append(response: &mut Response, cookie: HeaderValue) {
    response.headers_mut().append(header::SET_COOKIE, cookie);
}

pub(super) fn expire(h: &HeaderMap, r: &mut Response, name: &str) {
    if read(h, name).is_some() {
        append(r, set(name, "", 0));
    }
}

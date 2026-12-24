use super::*;
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE, ORIGIN};
pub fn ensure(ok: bool) -> Result<()> {
    if ok { Ok(()) } else { Err(Denied) }
}

pub fn singleton<'a>(h: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let mut v = h.get_all(name).iter();
    let first = v.next()?.to_str().ok()?;
    v.next().is_none().then_some(first)
}
pub fn origin(h: &HeaderMap, expected: &str) -> Result<()> {
    ensure(singleton(h, ORIGIN.as_str()) == Some(expected))
}
pub fn machine(h: &HeaderMap) -> Result<()> {
    ensure(!h.contains_key(ORIGIN) && !h.contains_key(AUTHORIZATION))
}
pub fn form<T: serde::de::DeserializeOwned>(h: &HeaderMap, b: &[u8]) -> Result<T> {
    ensure(singleton(h, CONTENT_TYPE.as_str()).is_some_and(|v| {
        v.split(';').next().is_some_and(|s| {
            s.trim()
                .eq_ignore_ascii_case("application/x-www-form-urlencoded")
        })
    }))?;
    serde_urlencoded::from_bytes(b).map_err(|_| Denied)
}
pub fn bearer(h: &HeaderMap) -> Result<&str> {
    let value = singleton(h, AUTHORIZATION.as_str()).ok_or(Denied)?;
    let token = value.strip_prefix("Bearer ").ok_or(Denied)?;
    ensure(token.len() <= 4096 && !token.is_empty())?;
    Ok(token)
}
pub fn no_store(mut r: Response) -> Response {
    for (name, value) in [
        ("cache-control", "no-store"),
        ("referrer-policy", "no-referrer"),
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "DENY"),
        (
            "content-security-policy",
            "default-src 'none'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'",
        ),
    ] {
        if !r.headers().contains_key(name) {
            r.headers_mut().insert(name, value.parse().unwrap());
        }
    }
    r
}

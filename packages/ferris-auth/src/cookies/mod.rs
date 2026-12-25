use axum::{
    http::{HeaderMap, HeaderValue, header},
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

pub(super) const COOKIE: &str = "__Host-better-auth.session_token";

pub(super) fn with_session_cookie(body: impl IntoResponse, token: &str, max_age: i64) -> Response {
    let mut response = body.into_response();
    let age = if max_age < 0 {
        String::new()
    } else {
        format!(" Max-Age={max_age};")
    };
    let cookie = format!("{COOKIE}={token}; Path=/;{age} Secure; HttpOnly; SameSite=Strict");
    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).expect("valid cookie"),
    );
    response
}

pub(crate) fn session_digest(headers: &HeaderMap) -> Option<String> {
    session_token(headers).map(digest)
}

pub(super) fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|header| header.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE)
        .map(|(_, token)| token)
        .filter(|token| {
            token.len() == 43
                && token
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        })
}

pub(crate) fn digest(token: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(token.as_bytes()))
}

pub(crate) fn random_token() -> String {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).expect("session randomness unavailable");
    URL_SAFE_NO_PAD.encode(bytes)
}

#[test]
fn stored_digest_format() {
    assert_eq!(digest("fixture"), "8W0F7GspJI0sYa2x6SY_eOT3us4blVAUotF4cs_kBk0");
}

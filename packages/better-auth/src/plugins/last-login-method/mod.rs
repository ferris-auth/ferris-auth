use axum::{
    http::{HeaderValue, header},
    response::Response,
};
pub fn last_login_method() -> auth_core::Plugin {
    auth_core::Plugin::LastLoginMethod
}

/// Resolve the primary method, independent of whether its plugin is enabled.
/// A method alone never authorizes a request or writes a cookie.
pub fn resolve_method(path: &str) -> Option<&'static str> {
    match path {
        "/sign-in/username" => Some("username"),
        "/sign-in/phone-number" => Some("phone-number"),
        "/passkey/finish" | "/passkey/verify-authentication" => Some("passkey"),
        _ => None,
    }
}

// Only after the session issuer has committed and set a fresh cookie.
pub(crate) fn after(path: &str, r: &mut Response) {
    if !r.status().is_success()
        || !r.headers().get_all(header::SET_COOKIE).iter().any(|h| {
            h.to_str().is_ok_and(|s| {
                s.starts_with("__Host-better-auth.session_token=") && !s.contains("Max-Age=0")
            })
        })
    {
        return;
    }
    let Some(method) = resolve_method(path) else {
        return;
    };
    let value = format!(
        "__Host-better-auth.last_used_login_method={method}; Max-Age=2592000; Path=/; Secure; SameSite=Lax"
    );
    r.headers_mut()
        .append(header::SET_COOKIE, HeaderValue::from_str(&value).unwrap());
}

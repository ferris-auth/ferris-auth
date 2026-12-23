use axum::{
    http::{HeaderValue, header},
    response::Response,
};
pub fn last_login_method() -> auth_core::Plugin {
    auth_core::Plugin::LastLoginMethod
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
    let method = match path {
        "/sign-in/username" => "username",
        "/passkey/finish" => "passkey",
        _ => return,
    };
    let value = format!(
        "__Host-better-auth.last_used_login_method={method}; Max-Age=2592000; Path=/; Secure; SameSite=Lax"
    );
    r.headers_mut()
        .append(header::SET_COOKIE, HeaderValue::from_str(&value).unwrap());
}

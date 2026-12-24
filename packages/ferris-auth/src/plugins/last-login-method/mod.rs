pub use auth_core::last_login::{BeforeStoreCookie, LastLoginOptions};
use axum::{
    http::{HeaderValue, header},
    response::Response,
};
pub fn last_login_method() -> auth_core::Plugin {
    auth_core::Plugin::LastLoginMethod
}
pub fn last_login_method_with(options: LastLoginOptions) -> auth_core::Plugin {
    auth_core::Plugin::LastLoginConfigured(options)
}

/// Resolve known primary methods independently of the registered routes.
pub fn resolve_method(path: &str) -> Option<&str> {
    match path {
        "/sign-in/username" => Some("username"),
        "/sign-in/phone-number" => Some("phone-number"),
        "/sign-in/email" | "/sign-up/email" => Some("email"),
        "/sign-in/email-otp" => Some("email-otp"),
        "/one-tap/callback" => Some("google"),
        "/passkey/finish" | "/passkey/verify-authentication" => Some("passkey"),
        v if v.starts_with("/magic-link/verify") => Some("magic-link"),
        v if v.starts_with("/callback/") => v.rsplit('/').next().filter(|s| !s.is_empty()),
        v if v.contains("siwe") => Some("siwe"),
        _ => None,
    }
}

pub(crate) fn issued_cookie(r: &Response) -> Option<&str> {
    if !r.status().is_success() {
        return None;
    }
    let mut values = r
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|h| {
            let cookie = h.to_str().ok()?;
            let value = cookie.strip_prefix("__Host-better-auth.session_token=")?;
            (!cookie.contains("Max-Age=0")).then_some(value.split(';').next()?)
        });
    let value = values.next()?;
    (!value.is_empty() && values.next().is_none()).then_some(value)
}
/// Produced only by the committed completion of a username challenge.
#[derive(Clone)]
pub(crate) struct CompletedUsernameMfa;

pub(crate) fn method<'a>(path: &'a str, opts: &LastLoginOptions, r: &Response) -> Option<&'a str> {
    let value = (opts.custom_resolve_method)(path)
        .or_else(|| r.extensions().get::<CompletedUsernameMfa>().map(|_| "username"))
        .or_else(|| resolve_method(path))?;
    ((1..=64).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)))
    .then_some(value)
}

// Only after the session issuer has committed and set a fresh cookie.
pub(crate) async fn after(path: &str, r: &mut Response, opts: Option<&LastLoginOptions>) {
    if issued_cookie(r).is_none() {
        return;
    }
    let default;
    let o = match opts {
        Some(opts) => opts,
        None => {
            default = LastLoginOptions::default();
            &default
        }
    };
    let Some(method) = method(path, o, r).filter(|m| (o.before_store_cookie)(path, m)) else {
        return;
    };
    if let Some(review) = o.before_store_cookie_async {
        if !matches!(
            tokio::time::timeout(std::time::Duration::from_secs(1), review(path, method)).await,
            Ok(true)
        ) {
            return;
        }
    }
    let value = format!(
        "{}={method}; Max-Age={}; Path=/; Secure; SameSite=Lax",
        o.cookie_name, o.max_age
    );
    if let Ok(cookie) = HeaderValue::from_str(&value) {
        r.headers_mut().append(header::SET_COOKIE, cookie);
    }
}

#[cfg(test)]
mod tests;

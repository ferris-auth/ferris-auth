use super::*;
use axum::{http::header::SET_COOKIE, response::Html};
const SESSION: &str = "__Host-better-auth.session_token";
const EXTRA: &str = ".oauth_logout_confirmation";
const TYPE: &str = "logout-confirmation+jwt";

fn cookie(r: &mut Response, suffix: &str, value: &str, age: u32) -> Result<()> {
    let out = format!(
        "{SESSION}{suffix}={value}; Path=/; Max-Age={age}; Secure; HttpOnly; SameSite=Strict"
    );
    r.headers_mut()
        .append(SET_COOKIE, out.parse().map_err(|_| Denied)?);
    Ok(())
}

pub(super) fn clear() -> Result<Response> {
    let mut r = Json(Value::Null).into_response();
    cookie(&mut r, "", "", 0)?;
    cookie(&mut r, EXTRA, "", 0)?;
    Ok(r)
}

pub(super) fn page(s: &Server, h: &HeaderMap, binding: &str) -> Result<Response> {
    ensure(
        singleton(h, "sec-fetch-mode") == Some("navigate")
            || singleton(h, "accept").is_some_and(|a| a.contains("text/html")),
    )?;
    let t = now_millis() / 1000;
    let v = json!({"iss":s.issuer,"aud":s.issuer,"iat":t,"exp":t+300,"jti":id(),"sub":binding});
    let raw = s.key.issue(TYPE, &v).ok_or(Denied)?;
    let mut r = Html(
        r#"<!doctype html><title>Sign out</title>
<form data-oidc-logout-confirmation method="post" action="/api/auth/oauth2/end-session/confirm">
<button name="action" value="confirm">Sign out of this session</button></form>"#,
    )
    .into_response();
    cookie(&mut r, EXTRA, &raw, 300)?;
    Ok(r)
}

pub(super) fn verify(s: &Server, h: &HeaderMap, binding: &str) -> Result<()> {
    let prefix = format!("{SESSION}{EXTRA}=");
    let mut fields = singleton(h, "cookie")
        .ok_or(Denied)?
        .split(';')
        .filter_map(|v| v.trim().strip_prefix(&prefix));
    let raw = fields.next().ok_or(Denied)?;
    ensure(fields.next().is_none())?;
    let v = s
        .key
        .verify(raw, TYPE, &s.issuer, &s.issuer)
        .ok_or(Denied)?;
    ensure(v["sub"] == binding)
}

use super::*;
use crate::auth::errors::error;
use axum::http::HeaderValue;
use serde_json::Value;

pub(in crate::auth) fn validate(name: &str) -> Result<String, Response> {
    let invalid = ("INVALID_USERNAME", "Username is invalid");
    let (code, msg) = match name.encode_utf16().count() {
        0 => invalid,
        1..=2 => ("USERNAME_TOO_SHORT", "Username is too short"),
        31.. => ("USERNAME_TOO_LONG", "Username is too long"),
        _ if name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_.".contains(&c)) =>
        {
            return Ok(name.to_ascii_lowercase());
        }
        _ => invalid,
    };
    Err(error(StatusCode::UNPROCESSABLE_ENTITY, code, msg))
}

pub(super) fn bad(key: &str, v: Option<&Value>, expected: &str) -> Response {
    let got = match v {
        None => "undefined",
        Some(Value::Null) => "null",
        Some(Value::Number(_)) => "number",
        Some(Value::Array(_)) => "array",
        Some(Value::String(_)) => "string",
        Some(Value::Bool(_)) => "boolean",
        _ => "object",
    };
    let msg = format!("[body.{key}] Invalid input: expected {expected}, received {got}");
    error(StatusCode::BAD_REQUEST, "VALIDATION_ERROR", &msg)
}

#[derive(Default)]
pub(in crate::auth) struct Options {
    pub callback: Option<HeaderValue>,
    pub transient: bool,
}
pub(super) fn options(auth: &Auth, body: &Value) -> Result<Options, Response> {
    if auth.managed.is_some_and(|policy| !policy.honor_sign_in_options) {
        return Ok(Options::default());
    }
    if let Some(v) = body.get("rememberMe").filter(|v| !v.is_boolean()) {
        return Err(bad("rememberMe", Some(v), "boolean"));
    }
    let mut options = Options {
        transient: body["rememberMe"] == false,
        callback: None,
    };
    if let Some(v) = body.get("callbackURL") {
        let url = v.as_str().ok_or_else(|| bad("callbackURL", Some(v), "string"))?;
        if !url.is_empty() {
            let invalid = || {
                error(
                    StatusCode::FORBIDDEN,
                    "INVALID_CALLBACK_URL",
                    "Invalid callbackURL",
                )
            };
            let origin = auth.origin.to_str().map_err(|_| invalid())?;
            let path = url.strip_prefix(origin).unwrap_or(url);
            if !path.starts_with('/')
                || path.starts_with("//")
                || path.contains('\\')
                || !url.bytes().all(|b| b.is_ascii_graphic())
            {
                return Err(invalid());
            }
            options.callback = Some(HeaderValue::from_str(url).map_err(|_| invalid())?);
        }
    }
    Ok(options)
}

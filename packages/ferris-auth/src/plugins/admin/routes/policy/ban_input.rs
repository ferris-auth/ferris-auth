use super::*;

pub(super) fn bind<'a>(
    auth: &Auth,
    id: &'a str,
    body: &'a Value,
    defaults: BanDefaults<'a>,
    now: i64,
) -> Result<Op<'a>, Response> {
    let invalid = || error(S::BAD_REQUEST, "VALIDATION_ERROR", "Invalid request");
    let fallback = defaults
        .reason
        .filter(|s| auth.managed.is_none() && !s.is_empty())
        .unwrap_or("No reason");
    let reason = match body.get("banReason") {
        None => fallback,
        Some(Value::String(s)) if s.is_empty() => fallback,
        Some(Value::String(s)) => s,
        _ => return Err(invalid()),
    };
    let Some(seconds) = body
        .get("banExpiresIn")
        .map(Value::as_i64)
        .unwrap_or(Some(0))
    else {
        return Err(invalid());
    };
    let seconds = if seconds == 0 && auth.managed.is_none() {
        i64::from(defaults.duration.0)
    } else {
        seconds
    };
    if !(0..=253402300799 - now / 1000).contains(&seconds) {
        return Err(invalid());
    }
    let until = (seconds != 0).then_some(now + seconds * 1000);
    Ok(Op::Ban(id, Some(reason), until, now))
}

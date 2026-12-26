use axum::{
    extract::Request,
    http::{HeaderMap, HeaderValue, Method, Uri, header, uri::Authority},
};

/// A browser fetch can omit Origin on a same-origin GET. Fetch metadata
/// qualifies the request context. The existing route authenticates its cookie.
pub(super) fn allows(origin: &HeaderValue, request: &Request) -> bool {
    let headers = request.headers();
    request.method() == Method::GET
        && request.uri().path() == "/get-session"
        && !headers.contains_key(header::ORIGIN)
        && !headers.contains_key(header::AUTHORIZATION)
        && !headers.contains_key("x-api-key")
        && one(headers, "sec-fetch-site") == Some("same-origin")
        && matches!(one(headers, "sec-fetch-mode"), Some("cors" | "same-origin"))
        && one(headers, "sec-fetch-dest") == Some("empty")
        && same_authority(origin, request)
}

fn one<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let mut values = headers.get_all(name).iter();
    let value = values.next()?.to_str().ok()?;
    values.next().is_none().then_some(value)
}

fn same_authority(origin: &HeaderValue, request: &Request) -> bool {
    let Some(origin) = origin.to_str().ok().and_then(|s| s.parse::<Uri>().ok()) else {
        return false;
    };
    let Some(expected) = origin.authority() else {
        return false;
    };
    let matches = |target: &Authority| {
        !target.as_str().contains('@')
            && target.host().eq_ignore_ascii_case(expected.host())
            && https_port(target).is_some_and(|port| https_port(expected) == Some(port))
    };
    let uri = request.uri();
    if uri.scheme_str().is_some_and(|scheme| scheme != "https") {
        return false;
    }
    let authority = uri.authority();
    let headers = request.headers();
    if headers.contains_key(header::HOST) {
        return one(headers, "host")
            .and_then(|host| host.parse::<Authority>().ok())
            .is_some_and(|host| matches(&host))
            && authority.is_none_or(matches);
    }
    authority.is_some_and(matches)
}

fn https_port(authority: &Authority) -> Option<u16> {
    let suffix = authority.as_str().strip_prefix(authority.host())?;
    if suffix.is_empty() {
        return Some(443);
    }
    let digits = suffix.strip_prefix(':')?;
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

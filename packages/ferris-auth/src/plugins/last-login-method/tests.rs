use super::*;
use axum::response::IntoResponse;
fn apply(o: &LastLoginOptions, ok: bool, clear: bool) -> Vec<String> {
    let mut r = ().into_response();
    if !ok {
        *r.status_mut() = axum::http::StatusCode::UNAUTHORIZED;
    }
    let v = if clear {
        "__Host-better-auth.session_token=; Max-Age=0"
    } else {
        "__Host-better-auth.session_token=synthetic"
    };
    r.headers_mut()
        .append(header::SET_COOKIE, HeaderValue::from_static(v));
    after("/sign-in/username", &mut r, Some(o));
    r.headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .skip(1)
        .map(|v| v.to_str().unwrap().to_owned())
        .collect()
}
#[test]
fn successful_issue_only() {
    let mut o = LastLoginOptions {
        cookie_name: "__Host-method".into(),
        max_age: 120,
        custom_resolve_method: |_| Some("password"),
        ..Default::default()
    };
    assert_eq!(
        apply(&o, true, false),
        ["__Host-method=password; Max-Age=120; Path=/; Secure; SameSite=Lax"]
    );
    assert!(apply(&o, false, false).is_empty());
    assert!(apply(&o, true, true).is_empty());
    o.before_store_cookie = |_, _| false;
    assert!(apply(&o, true, false).is_empty());
    o.before_store_cookie = |_, _| true;
    o.custom_resolve_method = |_| Some("x; Domain=other");
    assert!(apply(&o, true, false).is_empty());
}
#[test]
fn configuration_and_defaults() {
    for name in ["bad\r\n", "", "__Host-better-auth.session_token"] {
        let o = LastLoginOptions {
            cookie_name: name.into(),
            ..Default::default()
        };
        assert!(
            crate::Builder::default()
                .plugin(last_login_method_with(o))
                .is_err()
        );
    }
    let b = crate::Builder::default()
        .plugin(last_login_method_with(Default::default()))
        .unwrap();
    assert!(b.plugin(last_login_method()).is_err());
    assert_eq!(resolve_method("/callback/example"), Some("example"));
    assert_eq!(resolve_method("/sign-in/email"), Some("email"));
    assert_eq!(resolve_method("/sign-out"), None);
}

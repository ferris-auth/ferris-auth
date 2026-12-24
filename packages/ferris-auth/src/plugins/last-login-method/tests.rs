use super::*;
use axum::response::IntoResponse;
async fn apply(o: &LastLoginOptions, ok: bool, clear: bool) -> Vec<String> {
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
    after("/sign-in/username", &mut r, Some(o)).await;
    r.headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .skip(1)
        .map(|v| v.to_str().unwrap().to_owned())
        .collect()
}
#[tokio::test]
async fn successful_issue_only() {
    let mut o = LastLoginOptions {
        cookie_name: "__Host-method".into(),
        max_age: 120,
        custom_resolve_method: |_| Some("password"),
        ..Default::default()
    };
    assert_eq!(
        apply(&o, true, false).await,
        ["__Host-method=password; Max-Age=120; Path=/; Secure; SameSite=Lax"]
    );
    assert!(apply(&o, false, false).await.is_empty());
    assert!(apply(&o, true, true).await.is_empty());
    o.before_store_cookie = |_, _| false;
    assert!(apply(&o, true, false).await.is_empty());
    o.before_store_cookie = |_, _| true;
    o.custom_resolve_method = |_| Some("x; Domain=other");
    assert!(apply(&o, true, false).await.is_empty());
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

#[tokio::test]
async fn asynchronous_decision_has_a_deadline_and_preserves_sync_veto() {
    let mut o = LastLoginOptions {
        before_store_cookie_async: Some(|path, method| {
            Box::pin(async move {
                tokio::task::yield_now().await;
                path == "/sign-in/username" && method == "username"
            })
        }),
        ..Default::default()
    };
    assert_eq!(apply(&o, true, false).await.len(), 1);
    assert!(apply(&o, false, false).await.is_empty());
    o.before_store_cookie_async = Some(|_, _| Box::pin(async { false }));
    assert!(apply(&o, true, false).await.is_empty());
    o.before_store_cookie_async = Some(|_, _| Box::pin(std::future::pending()));
    assert!(apply(&o, true, false).await.is_empty());
    o.before_store_cookie = |_, _| false;
    o.before_store_cookie_async = Some(|_, _| panic!("sync veto must short-circuit"));
    assert!(apply(&o, true, false).await.is_empty());
}

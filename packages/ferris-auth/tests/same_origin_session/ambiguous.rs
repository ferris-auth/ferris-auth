use super::*;
use fixture::ORIGIN;

pub(super) async fn verify(f: &Fixture, valid: &[(&str, &str)]) {
    let path = "/api/auth/get-session";
    let app = &f.enabled;
    let duplicate = format!("{}; {}", f.cookie, f.cookie);
    let anonymous = (StatusCode::OK, Value::Null);
    assert_eq!(call(app, "GET", path, &duplicate, valid).await, anonymous);

    let mut headers = valid.to_vec();
    headers.push(("cookie", &f.cookie));
    assert_eq!(call(app, "GET", path, &f.cookie, &headers).await, anonymous);
    headers.pop();
    headers.push(("cookie", "theme=dark"));
    assert_eq!(
        call(app, "GET", path, &f.cookie, &headers).await.1["user"]["username"],
        "fixture"
    );

    for other in [ORIGIN, "https://other.example"] {
        let origins = [("origin", ORIGIN), ("origin", other)];
        for (method, route) in [
            ("GET", path),
            ("POST", "/api/auth/sign-out"),
            ("OPTIONS", path),
        ] {
            let denied = call(app, method, route, &f.cookie, &origins).await;
            assert_eq!(denied.0, StatusCode::FORBIDDEN);
        }
    }
    // The caller follows this with a valid session read and sign-out.
}

pub(super) async fn sign_out(f: &Fixture, valid: &[(&str, &str)], explicit: &[(&str, &str)]) {
    let path = "/api/auth/get-session";
    let browser = |cookie| call(&f.enabled, "GET", path, cookie, valid);
    for (method, route) in [
        ("HEAD", path),
        ("POST", "/api/auth/sign-out"),
        ("OPTIONS", path),
        ("GET", "/api/auth/organization/list"),
    ] {
        assert_eq!(
            call(&f.enabled, method, route, &f.cookie, valid).await.0,
            403
        );
    }
    assert_eq!(browser(&f.cookie).await.1["user"]["username"], "fixture");
    assert_eq!(
        call(
            &f.enabled,
            "POST",
            "/api/auth/sign-out",
            &f.cookie,
            explicit
        )
        .await
        .0,
        200
    );
    assert_eq!(browser(&f.cookie).await, (StatusCode::OK, Value::Null));
}

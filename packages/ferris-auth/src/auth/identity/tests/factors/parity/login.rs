use super::*;
mod hints;
mod proofs;
mod suppress;

fn hint(r: &Response) -> bool {
    find(r, "__Host-better-auth.last_used_login_method=").is_some()
}
const TRUST: &str = "__Host-better-auth.trust_device=";
const PENDING: &str = "__Host-better-auth.two_factor=";
const SESSION: &str = "__Host-better-auth.session_token=";

fn find<'a>(r: &'a Response, name: &str) -> Option<&'a str> {
    assert!(r.headers().get_all(header::SET_COOKIE).iter().all(|v| v.is_sensitive()));
    r.headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|h| h.to_str().ok())
        .find(|s| s.starts_with(name))
}

fn token(r: &Response, name: &str, max_age: i64) -> String {
    let s = find(r, name).unwrap();
    for attr in ["HttpOnly", "Secure", "Path=/", "SameSite=Strict"] {
        assert!(s.contains(attr))
    }
    assert!(s.contains(&format!("Max-Age={max_age};")));
    s.split(';').next().unwrap().to_owned()
}

async fn login(app: &Router, c: &str) -> Response {
    post(
        app,
        c,
        LOGIN,
        json!({"username":"fixture","password":PASSWORD}),
    )
    .await
}

async fn pending(app: &Router, c: &str, otp: bool) -> String {
    let r = login(app, c).await;
    assert_eq!(r.status(), 200);
    assert!(!hint(&r));
    let p = token(&r, PENDING, 600);
    assert!(find(&r, SESSION).unwrap().contains("Max-Age=0;"));
    let methods = if otp {
        json!(["totp", "otp"])
    } else {
        json!(["totp"])
    };
    assert_eq!(
        body(r).await,
        json!({"twoFactorRedirect":true,"twoFactorMethods":methods})
    );
    assert!(get(app, &p, "/get-session").await.is_null());
    p
}

fn options(trust: bool) -> TwoFactorOptions {
    TwoFactorOptions::default()
        .with_login_challenges(&[5; 32], trust)
        .unwrap()
}

#[tokio::test]
async fn otp_prelogin_withholds_session_and_rotates_trust() {
    let (_dir, app, db, c) = native::setup().await;
    enable(&app, &c).await;
    let (tx, mut rx) = unbounded_channel();
    let cfg = options(true)
        .with_otp(&[3; 32], move |_, code| {
            tx.send(code).unwrap();
            async { Ok(()) }
        })
        .unwrap();
    let app = app.layer(Extension(cfg));
    let p = pending(&app, &c, true).await;
    assert!(get(&app, &c, "/get-session").await.is_null());
    assert!(
        db.query("SELECT 1 FROM session", ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(post(&app, &p, SEND, json!({})).await.status(), 200);
    let code = rx.try_recv().unwrap();
    let prove = || {
        post(
            &app,
            &p,
            VERIFY,
            json!({"code":code.as_str(),"trustDevice":true}),
        )
    };
    let r = prove().await;
    assert_eq!(r.status(), 200);
    assert!(find(&r, PENDING).unwrap().contains("Max-Age=0;"));
    let first = token(&r, TRUST, 2592000);
    let session = cookie(&r);
    assert_eq!(body(r).await["user"]["twoFactorEnabled"], true);
    assert!(!get(&app, &session, "/get-session").await.is_null());
    expect(prove().await, 401, "INVALID_TWO_FACTOR_COOKIE").await;
    let bad = json!({"username":"fixture","password":"wrong password value"});
    assert_eq!(post(&app, &first, LOGIN, bad).await.status(), 401);
    let r = login(&app, &first).await;
    assert_eq!(r.status(), 200);
    assert!(hint(&r));
    let next = token(&r, TRUST, 2592000);
    assert!(first != next);
    assert!(body(r).await["user"].is_object());
    pending(&app, &first, true).await;
    db.execute("UPDATE verification SET expiresAt=1", ())
        .await
        .unwrap();
    pending(&app, &next, true).await;
}

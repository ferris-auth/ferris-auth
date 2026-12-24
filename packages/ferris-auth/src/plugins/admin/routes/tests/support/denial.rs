use super::*;

#[tokio::test]
async fn binding_and_logout() {
    let f = Fixture::init(true).await;
    let alice = target(&f, "alice").await;
    add(&f, &alice).await;
    let h = start(&f, &alice).await;
    let invalid = format!("{h}; {}", f.cookie);
    assert_eq!(
        request(&f.app, Method::POST, STOP, &invalid, None)
            .await
            .status(),
        401
    );
    assert_eq!(
        request(&f.app, Method::POST, "/sign-out", &h, None)
            .await
            .status(),
        200
    );
    assert_eq!(
        request(&f.app, Method::POST, STOP, &h, None).await.status(),
        401
    );
    assert_eq!(
        request(&f.app, Method::GET, LIST, &f.cookie, None)
            .await
            .status(),
        401
    );
}

#[tokio::test]
async fn revoked_member_cannot_resume() {
    let f = Fixture::init(true).await;
    let alice = target(&f, "alice").await;
    add(&f, &alice).await;
    let h = start(&f, &alice).await;
    f.db.execute("DELETE FROM member WHERE userId=?", [&alice[..]])
        .await
        .unwrap();
    add(&f, &alice).await;
    let r = request(&f.app, Method::GET, "/get-session", &h, None).await;
    assert_eq!(body(r).await, Value::Null);
    assert_eq!(
        request(&f.app, Method::POST, STOP, &h, None).await.status(),
        401
    );
}

#[tokio::test]
async fn protected_accounts_and_permissions() {
    let f = Fixture::init(true).await;
    let manager = target(&f, "manager").await;
    add(&f, &manager).await;
    let data = json!({"userId":manager});
    let attempt = |path| request(&f.app, Method::POST, path, &f.cookie, Some(data.clone()));
    assert_eq!(attempt(START).await.status(), 404);
    f.db.execute("UPDATE user SET role='admin' WHERE username='chief'", ())
        .await
        .unwrap();
    for path in [START, REMOVE] {
        assert_eq!(attempt(path).await.status(), 403);
    }
}

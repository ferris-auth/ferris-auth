use super::*;
use axum::{body::Body, http::Request};
use tower::ServiceExt;

#[tokio::test]
async fn require_browser_origin_and_live_session() {
    let svc = service();
    let (_d, c, app) = with_service(svc.clone()).await;
    let cookie = login(&app).await;
    let session = send(&app, "/api/auth/token", &cookie, "", None)
        .await
        .value();
    let raw = session["token"].as_str().unwrap();
    let token = issue(&app, &cookie).await;
    for (path, method, code) in [("/api/auth/token", "GET", 400), ("/mcp", "POST", 403)] {
        let req = Request::builder()
            .uri(path)
            .method(method)
            .header("cookie", &cookie)
            .header("origin", "https://wrong.invalid")
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap();
        assert_eq!(app.clone().oneshot(req).await.unwrap().status(), code);
    }
    assert!(svc.verify_session_token(&c, raw).await.is_some());
    c.execute("DELETE FROM session", ()).await.unwrap();
    assert!(svc.verify_session_token(&c, raw).await.is_none());
    call(&app, &token, 401).await;
}

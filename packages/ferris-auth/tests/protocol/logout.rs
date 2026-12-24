use super::*;
use axum::{body::Body, http::Request};
use tower::ServiceExt;
const END: &str = "/api/auth/oauth2/end-session";

#[tokio::test]
async fn end_session_hint() {
    let (_d, _, app) = fixture(service_id(), false).await;
    let other = login(&app).await;
    for mode in 0..3 {
        let cookie = login(&app).await;
        let t = authorize_id(&app, &cookie).await;
        let id = t["id_token"].as_str().unwrap();
        let token = t["access_token"].as_str().unwrap();
        let param = format!("id_token_hint={id}&client_id={CLIENT}");
        let url = format!("{END}?{param}");
        send(&app, &url, &other, "", None).await.check(400);
        send(
            &app,
            END,
            &cookie,
            "",
            Some(format!("id_token_hint={token}")),
        )
        .await
        .check(400);
        send(&app, INFO, "", token, None).await.check(200);
        let r = match mode {
            0 => send(&app, &url, &cookie, "", None).await,
            1 => send(&app, END, &cookie, "", Some(param)).await,
            _ => {
                send(
                    &app,
                    END,
                    &cookie,
                    "",
                    Some(json!({"id_token_hint":id}).to_string()),
                )
                .await
            }
        };
        r.check(200);
        assert!(r.1["set-cookie"].to_str().unwrap().contains("Max-Age=0"));
        send(&app, INFO, "", token, None).await.check(401);
    }
    authorize_id(&app, &other).await;
}

#[tokio::test]
async fn confirm_current_session_only() {
    let (_d, _, app) = fixture(service_id(), false).await;
    let cookie = login(&app).await;
    let t = authorize_id(&app, &cookie).await;
    let token = t["access_token"].as_str().unwrap();
    let other = login(&app).await;
    let req = Request::builder()
        .uri(END)
        .header("cookie", &cookie)
        .header("accept", "text/html")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), 200);
    let pending = res.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let path = format!("{END}/confirm");
    for (c, code) in [
        (cookie.clone(), 400),
        (format!("{other}; {pending}"), 400),
        (format!("{cookie}; {pending}; {pending}"), 400),
        (format!("{cookie}; {pending}"), 200),
        (format!("{cookie}; {pending}"), 400),
    ] {
        send(&app, &path, &c, "", Some("action=confirm".into()))
            .await
            .check(code);
    }
    send(&app, INFO, "", token, None).await.check(401);
    authorize_id(&app, &other).await;
}

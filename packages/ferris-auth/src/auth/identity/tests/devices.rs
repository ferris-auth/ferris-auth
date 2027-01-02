use super::*;
mod managed;
mod ownership;

const LIST: &str = "/list-sessions";
const ONE: &str = "/revoke-session";
const ALL: &str = "/revoke-sessions";
const OTHERS: &str = "/revoke-other-sessions";
const GET: &str = "/get-session";

fn cookie(r: &Response) -> String {
    r.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .into()
}
async fn login(app: &Router, user: &str) -> String {
    let r = post(app, "", LOGIN, json!({"username":user,"password":PASSWORD})).await;
    assert_eq!(r.status(), 200);
    cookie(&r)
}

#[tokio::test]
async fn list_and_revoke_owned_sessions() {
    let (_dir, app, _, c) = setup().await;
    let other = login(&app, "fixture").await;
    let list = get(&app, &c, LIST).await;
    assert_eq!(list.as_array().unwrap().len(), 2);
    let current = get(&app, &c, GET).await;
    let sid = &current["session"]["id"];
    let second = list
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] != *sid)
        .unwrap();
    let token = second["token"].as_str().unwrap();
    assert_eq!(token, format!("sid.{}", second["id"].as_str().unwrap()));
    let raw = other.split_once('=').unwrap().1;
    for value in [raw, &crate::auth::cookie::digest(raw)] {
        assert!(!list.to_string().contains(value));
    }
    for _ in 0..2 {
        let r = post(&app, &c, ONE, json!({"token":token})).await;
        assert!(!r.headers().contains_key("set-cookie"));
        assert_eq!(body(r).await, json!({"status":true}));
    }
    assert!(get(&app, &other, GET).await.is_null());
    let third = login(&app, "fixture").await;
    let r = request(&app, Method::POST, OTHERS, &c, None).await;
    assert_eq!(body(r).await, json!({"status":true}));
    assert!(get(&app, &third, GET).await.is_null());
    assert_eq!(get(&app, &c, LIST).await[0]["id"], *sid);
    let r = post(&app, &c, ONE, json!({"token":c.split_once('=').unwrap().1})).await;
    assert!(
        r.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
    assert!(get(&app, &c, GET).await.is_null());
}

#[tokio::test]
async fn list_requires_fresh_session_but_logout_all_still_works() {
    let (_dir, app, db, c) = native::setup().await;
    assert_eq!(post(&app, &c, ONE, json!({})).await.status(), 400);
    db.execute("UPDATE session SET createdAt=createdAt-86400000", ())
        .await
        .unwrap();
    let r = request(&app, Method::GET, LIST, &c, None).await;
    assert_eq!(r.status(), 403);
    assert_eq!(body(r).await["code"], "SESSION_NOT_FRESH");
    let other = login(&app, "fixture").await;
    let r = post(&app, &c, ALL, json!({})).await;
    assert!(
        r.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
    assert_eq!(body(r).await, json!({"status":true}));
    for session in [c, other] {
        assert_eq!(post(&app, &session, OTHERS, json!({})).await.status(), 401);
    }
}

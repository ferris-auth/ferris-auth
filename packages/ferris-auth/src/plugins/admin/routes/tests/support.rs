use super::*;
const START: &str = "/admin/impersonate-user";
const STOP: &str = "/admin/stop-impersonating";
const REMOVE: &str = "/admin/remove-user";
async fn target(f: &Fixture, name: &str) -> String {
    f.db.query("SELECT id FROM user WHERE username=?", [name])
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap()
        .get(0)
        .unwrap()
}
async fn add(f: &Fixture, user: &str) {
    f.db.execute(
        "INSERT INTO member(id,userId,organizationId,role,createdAt)
        SELECT ?,?,id,'member',1 FROM organization",
        params![id(), user],
    )
    .await
    .unwrap();
}
async fn start(f: &Fixture, user: &str) -> String {
    let r = request(
        &f.app,
        Method::POST,
        START,
        &f.cookie,
        Some(json!({"userId":user})),
    )
    .await;
    assert_eq!(r.status(), 200);
    let cookies = r
        .headers()
        .get_all("set-cookie")
        .iter()
        .map(|v| v.to_str().unwrap().split(';').next().unwrap())
        .collect::<Vec<_>>()
        .join("; ");
    let data = body(r).await;
    assert_eq!(data["user"]["id"], user);
    assert_eq!(data["session"]["impersonatedBy"], target(f, "chief").await);
    assert!(data["session"].get("token").is_none());
    cookies
}
#[tokio::test]
async fn bounded_restore() {
    let f = Fixture::init(true).await;
    let u = target(&f, "alice").await;
    let r = request(
        &f.app,
        Method::POST,
        START,
        &f.cookie,
        Some(json!({"userId":u})),
    )
    .await;
    assert_eq!(r.status(), 404);
    add(&f, &u).await;
    let h = start(&f, &u).await;
    let get = request(&f.app, Method::GET, "/get-session", &h, None).await;
    assert_eq!(body(get).await["user"]["id"], u);
    assert_eq!(
        request(&f.app, Method::GET, LIST, &h, None).await.status(),
        401
    );
    for code in [200, 401] {
        let r = request(&f.app, Method::POST, STOP, &h, None).await;
        assert_eq!(r.status(), code);
        if code == 200 {
            assert_eq!(body(r).await["user"]["username"], "chief");
        }
    }
    let h = start(&f, &u).await;
    f.db.execute("DELETE FROM session WHERE userId<>?", [u])
        .await
        .unwrap();
    assert_eq!(
        request(&f.app, Method::POST, STOP, &h, None).await.status(),
        401
    );
}

#[tokio::test]
async fn remove_requires_detachment() {
    let f = Fixture::init(true).await;
    let u = target(&f, "alice").await;
    let bob = target(&f, "bob").await;
    add(&f, &u).await;
    for (who, status) in [
        (target(&f, "chief").await, 400),
        (u, 400),
        (target(&f, "manager").await, 400),
        (bob.clone(), 200),
        (bob, 404),
    ] {
        let r = request(
            &f.app,
            Method::POST,
            REMOVE,
            &f.cookie,
            Some(json!({"userId":who})),
        )
        .await;
        assert_eq!(r.status(), status);
    }
    assert_eq!(f.fetch(LIST, 200).await["total"], 3);
}

mod denial;

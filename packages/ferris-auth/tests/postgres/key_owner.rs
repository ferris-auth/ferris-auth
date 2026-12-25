use super::*;
use ferris_auth::plugins::organization::Organization;

pub(super) async fn foreign_delete(
    app: &Router,
    owner_cookie: &str,
    db: &Postgres,
    session: &str,
    input: &Value,
) {
    let email = "key-owner-fixture@example.test";
    let user = json!({"name":"Second key user","email":email,"password":PASSWORD,
                      "data":{"username":"keyfixture"}});
    let created = send(app, owner_cookie, "admin/create-user", user, 200)
        .await
        .0;
    let row = json!({"userId":created["user"]["id"],"role":"member"});
    let org = Organization::configured(OrganizationOptions {
        teams: true,
        ..Default::default()
    });
    org.add_member_with(
        SeaOrmAdapter.into(),
        &db.connection().unwrap(),
        session,
        row,
    )
    .await
    .unwrap();
    let login = json!({"username":"keyfixture","password":PASSWORD});
    let (_, cookie) = send(app, "", "sign-in/username", login, 200).await;
    missing(app, &cookie, input).await;
    let remove = json!({"memberIdOrEmail":email});
    send(app, owner_cookie, "organization/remove-member", remove, 200).await;
}

pub(super) async fn missing(app: &Router, cookie: &str, input: &Value) {
    let request = Request::post("/api/auth/api-key/delete")
        .header("Origin", ORIGIN)
        .header("Content-Type", "application/json")
        .header("Cookie", cookie)
        .body(Body::from(input.to_string()))
        .unwrap();
    let reply = app.clone().oneshot(request).await.unwrap();
    assert_eq!(reply.status(), 404);
    let body = to_bytes(reply.into_body(), 4096).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({"code":"KEY_NOT_FOUND","message":"API Key not found"})
    );
}

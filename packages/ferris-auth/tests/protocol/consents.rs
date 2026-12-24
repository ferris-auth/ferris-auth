use super::*;
const BASE: &str = "/api/auth/oauth2";

#[tokio::test]
async fn consent_controls_isolate_grants() {
    let (_d, c, app) = with_service(service().self_service()).await;
    let cookie = login(&app).await;
    let list = format!("{BASE}/get-consents");
    send(&app, &list, "", "", None).await.check(401);
    let grant = issue(&app, &cookie).await;
    let grants = send(&app, &list, &cookie, "", None).await.value();
    let id = grants[0]["id"].as_str().unwrap();
    let one = format!("{BASE}/get-consent?id={id}");
    let item = send(&app, &one, &cookie, "", None).await.value();
    assert_eq!(item, grants[0]);
    assert_eq!(item["clientId"], CLIENT);
    assert_eq!(item["scopes"], json!(["mcp:read"]));
    assert!(item["createdAt"].as_str().unwrap().ends_with('Z'));
    let keep = issue(&app, &cookie).await;
    let update = format!("{BASE}/update-consent");
    let change = |v| Some(json!({"id":id,"update":{"scopes":v}}).to_string());
    send(&app, &update, &cookie, "", change(json!(["admin"])))
        .await
        .check(400);
    call(&app, &grant, 200).await;
    let r = send(&app, &update, &cookie, "", change(json!([]))).await;
    r.check(200);
    assert_eq!(r.value()["scopes"], json!([]));
    send(&app, &update, &cookie, "", change(json!(["mcp:read"])))
        .await
        .check(400);
    call(&app, &grant, 401).await;
    call(&app, &keep, 200).await;
    let delete = format!("{BASE}/delete-consent");
    let data = Some(json!({"id":id}).to_string());
    send(&app, &delete, &cookie, "", data.clone())
        .await
        .check(200);
    send(&app, &delete, &cookie, "", data).await.check(404);
    send(&app, &one, &cookie, "", None).await.check(404);
    let next = issue(&app, &cookie).await;
    call(&app, &grant, 401).await;
    call(&app, &next, 200).await;
    c.execute("UPDATE oauthConsent SET referenceId='elsewhere'", ())
        .await
        .unwrap();
    assert_eq!(
        send(&app, &list, &cookie, "", None).await.value(),
        json!([])
    );
    c.execute("DELETE FROM member", ()).await.unwrap();
    send(&app, &list, &cookie, "", None).await.check(401);
}

#[tokio::test]
async fn controls_opt_in_only() {
    let (_d, _, app) = local().await;
    let r = send(&app, &format!("{BASE}/get-consents"), "", "", None).await;
    assert_eq!(r.0, 404);
    let r = send(
        &app,
        &format!("{BASE}/authorize"),
        "",
        "",
        Some(String::new()),
    )
    .await;
    assert_eq!(r.0, 405);
}

#[tokio::test]
async fn missing_consent_fields() {
    let (_d, _, app) = with_service(service().self_service()).await;
    let cookie = login(&app).await;
    let id = "[body.id] Invalid input: expected string, received undefined";
    let edit = "[body.update] Invalid input: expected object, received undefined";
    for (path, message) in [
        ("delete-consent", id.to_owned()),
        ("update-consent", format!("{id}; {edit}")),
    ] {
        let r = send(
            &app,
            &format!("{BASE}/{path}"),
            &cookie,
            "",
            Some("{}".into()),
        )
        .await;
        r.check(400);
        assert_eq!(
            r.value(),
            json!({"code":"VALIDATION_ERROR","message":message})
        );
    }
}

use super::*;

#[tokio::test]
async fn owner_can_restore_manual_disable_but_never_terminal_disable() {
    let (_dir, app, db, cookie) = setup().await;
    let key = body(
        post(
            &app,
            &cookie,
            "/api-key/create",
            json!({"configId":"user","name":"Fixture"}),
        )
        .await,
    )
    .await;
    let id = key["id"].as_str().unwrap();
    let update = |change: Value| {
        let mut data = json!({"configId":"user","keyId":id});
        data.as_object_mut()
            .unwrap()
            .extend(change.as_object().unwrap().clone());
        post(&app, &cookie, "/api-key/update", data)
    };

    let reply = update(json!({"enabled":false})).await;
    assert_eq!(reply.status(), 200);
    assert_eq!(body(reply).await["enabled"], false);
    let renamed = body(update(json!({"name":"Renamed"})).await).await;
    assert_eq!(renamed["name"], "Renamed");
    assert_eq!(renamed["enabled"], false);
    assert_eq!(update(json!({"enabled":false})).await.status(), 200);
    let restored = update(json!({"enabled":true})).await;
    assert_eq!(restored.status(), 200);
    let restored = body(restored).await;
    assert_eq!(restored["enabled"], true);
    assert_eq!(restored["name"], "Renamed");
    assert!(restored.get("key").is_none());
    assert_eq!(update(json!({"enabled":true})).await.status(), 200);

    assert_eq!(update(json!({"enabled":false})).await.status(), 200);
    // Models a terminal host write that sets an already-disabled key false.
    db.execute("UPDATE apikey SET enabled=0 WHERE id=?", [id])
        .await
        .unwrap();
    let denied = update(json!({"enabled":true})).await;
    assert_eq!(denied.status(), 400);
    assert_eq!(body(denied).await["code"], "KEY_REACTIVATION_FORBIDDEN");
    assert_eq!(update(json!({"enabled":false})).await.status(), 200);
    assert_eq!(update(json!({"enabled":true})).await.status(), 400);
}

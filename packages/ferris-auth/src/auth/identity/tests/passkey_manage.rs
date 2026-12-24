use super::*;

#[tokio::test]
async fn owner_metadata() {
    let (_d, app, _, cookie) = native::setup().await;
    let list = "/passkey/list-user-passkeys";
    let delete = "/passkey/delete-passkey";
    let update = "/passkey/update-passkey";
    let _key = super::passkeys::register(&app, &cookie).await;
    let keys = get(&app, &cookie, list).await;
    assert_eq!(keys.as_array().unwrap().len(), 1);
    let item = &keys[0];
    assert!(item["credentialID"].is_string());
    assert!(item["createdAt"].as_str().unwrap().ends_with('Z'));
    assert!(item.get("publicKey").is_none());
    let mut input = json!({"id":item["id"],"name":" "});
    assert_eq!(post(&app, &cookie, update, input.clone()).await.status(), 400);
    input["name"] = json!("  hardware  ");
    let r = post(&app, &cookie, update, input.clone()).await;
    assert_eq!(body(r).await["passkey"]["name"], "hardware");
    assert_eq!(get(&app, &cookie, list).await[0]["name"], "hardware");
    let foreign = json!({"id":id(),"name":"other"});
    for path in [delete, update] {
        assert_eq!(post(&app, "", path, input.clone()).await.status(), 401);
        let unknown = post(&app, &cookie, path, foreign.clone()).await;
        assert_eq!(unknown.status(), 404);
        assert_eq!(body(unknown).await["code"], "PASSKEY_NOT_FOUND");
    }
    assert_eq!(
        body(post(&app, &cookie, delete, input.clone()).await).await,
        json!({"status":true})
    );
    assert_eq!(post(&app, &cookie, delete, input).await.status(), 404);
    assert_eq!(get(&app, &cookie, list).await, json!([]));
}

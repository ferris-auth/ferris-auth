use super::*;
mod policy;
mod upstream;

#[tokio::test]
async fn owner_metadata() {
    let (_d, app, _, cookie) = native::setup().await;
    let list = "/passkey/list-user-passkeys";
    let delete = "/passkey/delete-passkey";
    let update = "/passkey/update-passkey";
    let _key = super::passkeys::register(&app, &cookie).await;
    let response = request(&app, Method::GET, list, &cookie, None).await;
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["cache-control"], "private, no-store");
    let keys = body(response).await;
    assert_eq!(keys.as_array().unwrap().len(), 1);
    let item = &keys[0];
    assert!(item["credentialID"].is_string());
    assert!(item["createdAt"].as_str().unwrap().ends_with('Z'));
    let public = item["publicKey"].as_str().unwrap();
    assert!(
        base64::engine::general_purpose::STANDARD
            .decode(public)
            .is_ok()
    );
    let legacy = get(&app, &cookie, "/passkey").await;
    assert!(legacy[0].get("publicKey").is_none());
    for path in [list, delete, update] {
        let r = if path == list {
            request(&app, Method::GET, path, "", None).await
        } else {
            post(&app, "", path, json!({"id":item["id"],"name":"other"})).await
        };
        assert_eq!(r.status(), 401);
        assert_eq!(
            body(r).await,
            json!({"code":"UNAUTHORIZED","message":"Unauthorized"})
        );
    }
    let mut input = json!({"id":item["id"],"name":" "});
    let blank = post(&app, &cookie, update, input.clone()).await;
    assert_eq!(blank.status(), 400);
    assert_eq!(
        body(blank).await,
        json!({"code":"VALIDATION_ERROR",
        "message":"[body.name] Too small: expected string to have >=1 characters"})
    );
    input["name"] = json!("  hardware  ");
    let r = post(&app, &cookie, update, input.clone()).await;
    let renamed = body(r).await;
    assert_eq!(renamed["passkey"]["name"], "hardware");
    assert_eq!(renamed["passkey"]["publicKey"], public);
    assert_eq!(get(&app, &cookie, list).await[0]["name"], "hardware");
    let foreign = json!({"id":id(),"name":"other"});
    for path in [delete, update] {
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

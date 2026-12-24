use super::*;

#[tokio::test]
async fn standalone_username_update_normalizes_and_preserves_display() {
    let f = Fixture::init(true).await;
    let users = f.fetch(LIST, 200).await;
    let user = &users["users"][0];
    let id = user["id"].as_str().unwrap();
    let change = |data| {
        request(
            &f.app,
            Method::POST,
            "/admin/update-user",
            &f.cookie,
            Some(json!({"userId":id,"data":data})),
        )
    };
    let before = user["displayUsername"].clone();
    let invalid = change(json!({"name":"Do not write","username":"bad user"})).await;
    assert_eq!(invalid.status(), 400);
    assert_eq!(body(invalid).await["code"], "INVALID_USERNAME");
    let duplicate = change(json!({"username":"BOB"})).await;
    assert_eq!(duplicate.status(), 400);
    assert_eq!(body(duplicate).await["code"], "USERNAME_IS_ALREADY_TAKEN");
    let renamed = change(json!({"username":"NeW.Name"})).await;
    assert_eq!(renamed.status(), 200);
    let renamed = body(renamed).await;
    assert_eq!(renamed["username"], "new.name");
    assert_eq!(renamed["name"], user["name"]);
    assert_eq!(renamed["displayUsername"], before);
    let readback = f.fetch(&format!("{GET}?id={id}"), 200).await;
    assert_eq!(readback["username"], "new.name");
}

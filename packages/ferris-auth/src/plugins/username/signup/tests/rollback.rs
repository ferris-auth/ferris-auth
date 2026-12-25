use super::*;

fn payload(email: &str, username: &str) -> Value {
    json!({"email":email,"username":username,"name":"Requested profile","password":PASSWORD})
}

#[tokio::test]
async fn standalone_signup_masks_email_duplicates_and_rolls_back_credentials_failure() {
    let f = fixture::setup().await;
    let first = submit(&f.app, payload("owner@example.test", "original")).await;
    assert_eq!(first.status(), 200);
    let stored = body(first).await;

    let same_email = submit(&f.app, payload("OWNER@EXAMPLE.TEST", "different")).await;
    assert_eq!(same_email.status(), 200);
    assert!(!same_email.headers().contains_key("set-cookie"));
    let synthetic = body(same_email).await;
    assert!(synthetic["token"].is_null());
    assert_eq!(synthetic["user"]["username"], "different");
    assert_ne!(synthetic["user"]["id"], stored["user"]["id"]);
    assert_eq!(f.count("user").await, 1);
    assert_eq!(f.count("account").await, 1);

    let same_username = submit(&f.app, payload("other@example.test", "ORIGINAL")).await;
    assert_eq!(same_username.status(), 400);
    assert_eq!(
        body(same_username).await["code"],
        "USERNAME_IS_ALREADY_TAKEN"
    );

    let mut forged = payload("forged@example.test", "forged");
    forged["role"] = json!("superadmin");
    forged["organizationId"] = json!("victim");
    assert_eq!(submit(&f.app, forged).await.status(), 422);

    f.db.execute(
        "CREATE TRIGGER reject_signup BEFORE INSERT ON account BEGIN SELECT RAISE(IGNORE); END",
        (),
    )
    .await
    .unwrap();
    let blocked = submit(&f.app, payload("blocked@example.test", "blocked")).await;
    assert_eq!(blocked.status(), 503);
    assert!(!blocked.headers().contains_key("set-cookie"));
    assert_eq!(f.count("user").await, 1);
    assert_eq!(f.count("account").await, 1);
    assert_eq!(f.count("member").await, 0);
    assert_eq!(f.count("session").await, 0);
    assert_eq!(f.count("organization").await, 0);
}

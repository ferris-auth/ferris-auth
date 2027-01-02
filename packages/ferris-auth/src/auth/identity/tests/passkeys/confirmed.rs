use super::*;

#[tokio::test]
async fn credential_rotation_preserves_keys_until_new_password_is_confirmed() {
    let (_dir, app, db, cookie) = setup().await;
    register(&app, &cookie).await;
    let list = get(&app, &cookie, "/passkey").await;
    let replacement = "replacement password for fixture";
    let count = db
        .execute(
            "UPDATE account SET password=? WHERE providerId='credential'",
            [hash_password(replacement).unwrap()],
        )
        .await
        .unwrap();
    assert_eq!(count, 1);
    let register = json!({"password": PASSWORD});
    let denied = post(&app, &cookie, "/passkey/register", register).await;
    assert_eq!(denied.status(), 401);
    let path = "/passkey/revoke";
    let revoke = |password: &str| json!({"id":list[0]["id"],"password":password});
    assert_eq!(
        post(&app, &cookie, path, revoke(PASSWORD)).await.status(),
        401
    );
    assert_eq!(get(&app, &cookie, "/passkey").await, list);
    assert_eq!(
        post(&app, &cookie, path, revoke(replacement))
            .await
            .status(),
        204
    );
    assert_eq!(get(&app, &cookie, "/passkey").await, json!([]));
}

#[tokio::test]
async fn failed_registration_rolls_back_challenge_pruning() {
    let (_dir, app, db, cookie) = setup().await;
    let path = "/passkey/register";
    let proof = json!({"password":PASSWORD});
    assert_eq!(post(&app, &cookie, path, proof.clone()).await.status(), 200);
    let expired = db
        .execute(
            "UPDATE verification SET expiresAt=1 WHERE identifier='auth-passkey'",
            (),
        )
        .await
        .unwrap();
    assert_eq!(expired, 1);
    db.execute_batch(
        "CREATE TRIGGER reject_start BEFORE INSERT ON verification
         BEGIN SELECT RAISE(ABORT,'fixture failure'); END;",
    )
    .await
    .unwrap();
    assert_eq!(post(&app, &cookie, path, proof).await.status(), 503);
    let retained = db
        .execute(
            "DELETE FROM verification WHERE identifier='auth-passkey' AND expiresAt=1",
            (),
        )
        .await
        .unwrap();
    assert_eq!(retained, 1);
}

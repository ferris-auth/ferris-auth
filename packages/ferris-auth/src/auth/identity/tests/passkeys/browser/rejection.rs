use super::*;

#[tokio::test]
async fn session_challenge_and_kind_are_bound() {
    let (_dir, app, db, session) = native::setup().await;
    let mut key = SoftPasskey::new(true);
    let (proof, cookie, _) = create(&app, &session, &mut key).await;
    let anon = request(&app, Method::GET, CREATE, "", None).await;
    assert_eq!(anon.status(), 401);
    assert_eq!(post(&app, "", REGISTER, proof.clone()).await.status(), 401);
    assert_eq!(
        post(&app, &session, REGISTER, proof.clone()).await.status(),
        400
    );
    let wrong = post(&app, &cookie, AUTH, proof.clone()).await;
    assert_eq!(body(wrong).await["code"], "CHALLENGE_NOT_FOUND");
    assert_eq!(
        post(&app, &cookie, REGISTER, proof.clone()).await.status(),
        400
    );
    let (_, new) = options(&app, CREATE, &session).await;
    let wrong = post(&app, &new, REGISTER, proof.clone()).await;
    assert_eq!(body(wrong).await["code"], "FAILED_TO_VERIFY_REGISTRATION");
    let (proof, cookie, _) = create(&app, &session, &mut key).await;
    db.execute(
        "UPDATE verification SET expiresAt=0 WHERE identifier='auth-passkey'",
        (),
    )
    .await
    .unwrap();
    assert_eq!(post(&app, &cookie, REGISTER, proof).await.status(), 400);
    assert_eq!(
        get(&app, &session, "/passkey/list-user-passkeys").await,
        json!([])
    );
}

#[tokio::test]
async fn discovery_requires_current_credential_and_eligible_user() {
    let (_dir, app, db, session) = native::setup().await;
    let mut key = SoftPasskey::new(true);
    let (proof, token, handle) = create(&app, &session, &mut key).await;
    let item = body(post(&app, &token, REGISTER, proof).await).await;
    let id = &item["credentialID"];
    for invalid in [Value::Null, json!(URL_SAFE_NO_PAD.encode([0; 16]))] {
        let (proof, cookie) = assertion(&app, &mut key, id, &invalid).await;
        assert_eq!(post(&app, &cookie, AUTH, proof).await.status(), 401);
    }
    let (mut proof, cookie) = assertion(&app, &mut key, id, &handle).await;
    proof["response"]["response"]["signature"] = json!("AA");
    let bad = post(&app, &cookie, AUTH, proof).await;
    assert_eq!(body(bad).await["code"], "AUTHENTICATION_FAILED");
    let (proof, cookie) = assertion(&app, &mut key, id, &handle).await;
    db.execute("UPDATE user SET banned=1", ()).await.unwrap();
    let r = post(&app, &cookie, AUTH, proof).await;
    assert_eq!(r.status(), 401);
    assert!(!r.headers().contains_key("set-cookie"));
    db.execute("UPDATE user SET banned=0", ()).await.unwrap();
    let (proof, cookie) = assertion(&app, &mut key, id, &handle).await;
    db.execute("DELETE FROM passkey", ()).await.unwrap();
    assert_eq!(post(&app, &cookie, AUTH, proof).await.status(), 401);
}

use super::*;

async fn reject_sessions(db: &Connection) {
    db.execute("CREATE TRIGGER refuse_session BEFORE INSERT ON session BEGIN SELECT RAISE(ABORT, 'fixture'); END",()).await.unwrap();
}

#[tokio::test]
async fn registration_can_issue_a_new_session() {
    let (_dir, app, db, session) = native::setup().await;
    let mut key = SoftPasskey::new(true);
    let (mut proof, token, handle) = create(&app, &session, &mut key).await;
    proof["createSession"] = json!(true);
    let r = post(&app, &token, REGISTER, proof).await;
    assert_eq!(r.status(), 200);
    let new_cookie = cookie_pair(&r);
    assert_ne!(new_cookie, session);
    let item = body(r).await;
    let current = get(&app, &new_cookie, "/get-session").await;
    assert_eq!(item["session"], current["session"]);
    assert_eq!(item["user"], current["user"]);
    assert_eq!(item["userId"], current["user"]["id"]);
    assert!(get(&app, &session, "/get-session").await.is_null());
    assert_eq!(item["name"], "Desk");
    reject_sessions(&db).await;
    let (proof, cookie) = assertion(&app, &mut key, &item["credentialID"], &handle).await;
    let failed = post(&app, &cookie, AUTH, proof).await;
    assert_eq!(failed.status(), 503);
    assert!(!failed.headers().contains_key("set-cookie"));
    let rows = get(&app, &new_cookie, "/passkey/list-user-passkeys").await;
    assert_eq!(rows[0]["counter"], item["counter"]);
}

#[tokio::test]
async fn failed_issuance_rolls_back_registration() {
    let (_dir, app, db, session) = native::setup().await;
    reject_sessions(&db).await;
    let (mut proof, token, _) = create(&app, &session, &mut SoftPasskey::new(true)).await;
    proof["createSession"] = json!(true);
    let r = post(&app, &token, REGISTER, proof.clone()).await;
    assert_eq!(r.status(), 503);
    assert!(!r.headers().contains_key("set-cookie"));
    assert_eq!(
        get(&app, &session, "/passkey/list-user-passkeys").await,
        json!([])
    );
    assert_eq!(post(&app, &token, REGISTER, proof).await.status(), 400);
}

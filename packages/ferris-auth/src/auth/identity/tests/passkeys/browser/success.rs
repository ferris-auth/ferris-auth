use super::*;

#[tokio::test]
async fn discovery_and_signed_in_options() {
    let (_dir, app, db, session) = native::setup().await;
    let mut key = SoftPasskey::new(true);
    let (proof, token, handle) = create(&app, &session, &mut key).await;
    let r = post(&app, &token, REGISTER, proof.clone()).await;
    assert_eq!(r.status(), 200);
    let item = body(r).await;
    assert_eq!(item["credentialID"], proof["response"]["rawId"]);
    assert_eq!(item["name"], "Desk");
    assert_eq!(item["transports"], "usb,nfc");
    assert_eq!(item["aaguid"].as_str().unwrap().len(), 36);
    let public = item["publicKey"].as_str().unwrap();
    assert!(
        base64::engine::general_purpose::STANDARD
            .decode(public)
            .is_ok()
    );
    let replay = post(&app, &token, REGISTER, proof).await;
    assert_eq!(body(replay).await["code"], "CHALLENGE_NOT_FOUND");
    let descriptor =
        json!([{"type":"public-key","id":item["credentialID"],"transports":["usb","nfc"]}]);
    assert_eq!(
        get(&app, &session, CREATE).await["excludeCredentials"],
        descriptor
    );
    let (named, cookie) = options(&app, GET, &session).await;
    assert_eq!(named["allowCredentials"], descriptor);
    let opts = json!({"publicKey":named});
    let signed = key
        .do_authentication(
            Url::parse(ORIGIN).unwrap(),
            serde_json::from_value(opts).unwrap(),
        )
        .unwrap();
    let login = post(&app, &cookie, AUTH, json!({"response":signed})).await;
    assert_eq!(login.status(), 200);
    let (proof, cookie) = assertion(&app, &mut key, &item["credentialID"], &handle).await;
    let r = post(&app, &cookie, AUTH, proof.clone()).await;
    assert_eq!(r.status(), 200);
    let login_cookie = cookie_pair(&r);
    let result = body(r).await;
    assert_eq!(result["user"]["id"], item["userId"]);
    assert_eq!(result["session"]["userId"], item["userId"]);
    assert!(result["session"].get("token").is_none());
    assert_eq!(get(&app, &login_cookie, "/get-session").await, result);
    assert_eq!(post(&app, &cookie, AUTH, proof).await.status(), 400);
    let counter: i64 = db
        .query("SELECT counter FROM passkey", ())
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap()
        .get(0)
        .unwrap();
    assert!(counter > item["counter"].as_i64().unwrap());
}

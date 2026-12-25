use super::*;

#[tokio::test]
async fn backup_rollback_and_device_revocation() {
    let (_dir, app, db, c) = setup().await;
    let codes = enable(&app, &c).await;
    let app = app.layer(Extension(options(true)));
    let p = pending(&app, &c, false).await;
    let prove = || {
        post(
            &app,
            &p,
            BACKUP,
            json!({"code":codes[0],"trustDevice":true}),
        )
    };
    db.execute(
        "CREATE TRIGGER no_session BEFORE INSERT ON session BEGIN SELECT RAISE(IGNORE); END",
        (),
    )
    .await
    .unwrap();
    assert_eq!(prove().await.status(), 401);
    db.execute("DROP TRIGGER no_session", ()).await.unwrap();
    let ok = prove().await;
    assert_eq!(ok.status(), 200);
    let trust = token(&ok, TRUST, 2592000);
    assert_eq!(prove().await.status(), 401);
    let p2 = pending(&app, "", false).await;
    let cookies = format!("{}; {trust}", cookie(&ok));
    let r = post(&app, &cookies, DISABLE, password()).await;
    assert_eq!(r.status(), 200);
    assert!(find(&r, TRUST).unwrap().contains("Max-Age=0;"));
    assert!(
        db.query("SELECT 1 FROM verification", ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .is_none()
    );
    enable(&app, &cookie(&r)).await;
    pending(&app, &trust, false).await;
    assert_eq!(
        post(&app, &p2, BACKUP, json!({"code":codes[1]}))
            .await
            .status(),
        401
    );
}

#[tokio::test]
async fn totp_and_stale_challenge_controls() {
    let (_dir, app, db, c) = setup().await;
    let codes = enable(&app, &c).await;
    let data = body(post(&app, &c, "/two-factor/get-totp-uri", password()).await).await;
    let url = Url::parse(data["totpURI"].as_str().unwrap()).unwrap();
    let seed = url.query_pairs().find(|(k, _)| k == "secret").unwrap().1;
    let otp = totp_rs::Builder::new()
        .with_secret(totp_rs::Secret::try_from_base32(seed.into_owned()).unwrap())
        .build()
        .unwrap();
    let app = app.layer(Extension(options(false)));
    let p = pending(&app, &c, false).await;
    let code = otp.generate(now_millis() as u64 / 1000 + 30).to_string();
    let verify = "/two-factor/verify-totp";
    let proof = json!({"code":code,"trustDevice":true});
    let ok = post(&app, &p, verify, proof.clone()).await;
    assert_eq!(ok.status(), 200);
    assert!(find(&ok, TRUST).is_none());
    let p = pending(&app, &cookie(&ok), false).await;
    assert_eq!(post(&app, &p, verify, proof).await.status(), 401);
    let recovery = json!({"code":codes[0]});
    db.execute("UPDATE verification SET expiresAt=1", ())
        .await
        .unwrap();
    assert_eq!(post(&app, &p, BACKUP, recovery.clone()).await.status(), 401);
    let p = pending(&app, "", false).await;
    // A credential replacement invalidates even a still-live challenge.
    db.execute(
        "UPDATE account SET password=?",
        [hash_password(PASSWORD).unwrap()],
    )
    .await
    .unwrap();
    assert_eq!(post(&app, &p, BACKUP, recovery.clone()).await.status(), 401);
    let p = pending(&app, "", false).await;
    db.execute("DELETE FROM member", ()).await.unwrap();
    assert_eq!(post(&app, &p, BACKUP, recovery).await.status(), 401);
}

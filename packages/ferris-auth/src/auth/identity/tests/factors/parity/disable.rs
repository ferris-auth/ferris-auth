use super::*;

#[tokio::test]
async fn disable_rechecks_rolls_back_and_revokes() {
    let (_dir, app, db, c) = native::setup().await;
    let (app, mut rx) = delivery(app);
    let codes = enable(&app, &c).await;
    let before = get(&app, &c, "/get-session").await;
    let other = another(&app, &codes).await;
    let old = issue(&app, &other, &mut rx).await;
    let _ = issue(&app, &c, &mut rx).await;
    let disable = |v| post(&app, &c, DISABLE, v);
    assert_eq!(post(&app, "", DISABLE, password()).await.status(), 401);
    expect(disable(json!({})).await, 400, "VALIDATION_ERROR").await;
    expect(
        disable(json!({"password":"wrong"})).await,
        400,
        "INVALID_PASSWORD",
    )
    .await;
    db.execute(
        "CREATE TRIGGER skip_issue BEFORE INSERT ON session BEGIN SELECT RAISE(IGNORE); END",
        (),
    )
    .await
    .unwrap();
    assert_eq!(disable(password()).await.status(), 401);
    db.execute("DROP TRIGGER skip_issue", ()).await.unwrap();
    assert_eq!(
        get(&app, &c, "/get-session").await["user"]["twoFactorEnabled"],
        true
    );
    assert_eq!(redeem(&app, &other, &old).await.status(), 200);
    let _ = issue(&app, &other, &mut rx).await;
    let ok = disable(password()).await;
    assert_eq!(ok.status(), 200);
    let new = cookie(&ok);
    assert_eq!(body(ok).await, json!({"status":true}));
    for stale in [&c, &other] {
        assert!(get(&app, stale, "/get-session").await.is_null());
        assert_eq!(post(&app, stale, DISABLE, password()).await.status(), 401);
    }
    let after = get(&app, &new, "/get-session").await;
    assert_eq!(after["user"]["twoFactorEnabled"], false);
    assert_ne!(before["session"]["id"], after["session"]["id"]);
    assert_eq!(
        before["session"]["expiresAt"],
        after["session"]["expiresAt"]
    );
    for table in [
        "twoFactor",
        "factor_state",
        "factor_session",
        "verification",
    ] {
        assert!(
            db.query(&format!("SELECT 1 FROM {table}"), ())
                .await
                .unwrap()
                .next()
                .await
                .unwrap()
                .is_none()
        );
    }
    let r = post(&app, &new, BACKUP, json!({"code":codes[1]})).await;
    expect(r, 400, "BACKUP_CODES_NOT_ENABLED").await;
    let login = json!({"username":"fixture","password":PASSWORD});
    assert_eq!(post(&app, "", LOGIN, login).await.status(), 200);
    enable(&app, &new).await;
    assert_eq!(
        post(&app, &new, BACKUP, json!({"code":codes[1]}))
            .await
            .status(),
        401
    );
}

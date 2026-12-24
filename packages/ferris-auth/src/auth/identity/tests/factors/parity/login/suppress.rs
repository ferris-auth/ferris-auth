use super::*;

#[tokio::test]
async fn recovery_without_session_consumes_only_valid_proof_and_never_grants_trust() {
    let (_dir, app, db, c) = native::setup().await;
    let codes = enable(&app, &c).await;
    let user = get(&app, &c, "/get-session").await["user"].clone();
    let mut keys = user
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect::<Vec<_>>();
    keys.sort();
    assert_eq!(
        keys.join(" "),
        "banExpires banReason banned createdAt displayUsername email emailVerified id image name role twoFactorEnabled updatedAt username"
    );
    let app = app.layer(Extension(options(true)));
    let p = pending(&app, &c, false).await;
    let req = |code: &Value| json!({"code":code,"disableSession":true,"trustDevice":true});
    let invalid = post(&app, &p, BACKUP, req(&json!("invalid"))).await;
    expect(invalid, 401, "INVALID_BACKUP_CODE").await;
    assert!(get(&app, &p, "/get-session").await.is_null());
    let ok = post(&app, &p, BACKUP, req(&codes[0])).await;
    assert_eq!(ok.status(), 200);
    assert!(find(&ok, SESSION).is_none() && find(&ok, TRUST).is_none());
    assert!(find(&ok, PENDING).unwrap().contains("Max-Age=0;"));
    assert!(!hint(&ok));
    assert_eq!(body(ok).await, json!({"user":user}));
    for table in ["session", "verification"] {
        let sql = format!("SELECT 1 FROM {table}");
        assert!(
            db.query(&sql, ())
                .await
                .unwrap()
                .next()
                .await
                .unwrap()
                .is_none()
        );
    }
    let login = |code: &Value| json!({"code":code,"disableSession":false});
    expect(
        post(&app, &p, BACKUP, login(&codes[1])).await,
        401,
        "INVALID_TWO_FACTOR_COOKIE",
    )
    .await;
    let next = pending(&app, "", false).await;
    expect(
        post(&app, &next, BACKUP, login(&codes[0])).await,
        401,
        "INVALID_BACKUP_CODE",
    )
    .await;
    let ok = post(&app, &next, BACKUP, login(&codes[1])).await;
    assert_eq!(ok.status(), 200);
    assert!(find(&ok, SESSION).is_some());
    assert_eq!(body(ok).await, json!({"user":user}));
}

#[tokio::test]
async fn session_suppression_cannot_avoid_the_factor_lock() {
    let (_dir, app, db, c) = native::setup().await;
    let codes = enable(&app, &c).await;
    let app = app.layer(Extension(options(true)));
    let p = pending(&app, &c, false).await;
    let before = now_millis();
    for _ in 0..5 {
        let wrong = json!({"code":"invalid","disableSession":true});
        expect(
            post(&app, &p, BACKUP, wrong).await,
            401,
            "INVALID_BACKUP_CODE",
        )
        .await;
    }
    let row = db
        .query("SELECT lockedUntil FROM twoFactor", ())
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    let until = row.get::<i64>(0).unwrap();
    drop(row);
    assert!((before + 300000..=now_millis() + 300000).contains(&until));
    for suppress in [true, false] {
        let valid = json!({"code":codes[0],"disableSession":suppress,"trustDevice":true});
        let denied = post(&app, &p, BACKUP, valid).await;
        assert_eq!(denied.status(), 401);
        assert!(!denied.headers().contains_key(header::SET_COOKIE));
    }
    assert!(get(&app, &p, "/get-session").await.is_null());
    db.execute("UPDATE twoFactor SET lockedUntil=1", ())
        .await
        .unwrap();
    let res = post(&app, &p, BACKUP, json!({"code":codes[0]})).await;
    assert_eq!(res.status(), 200);
}

use super::*;

async fn server(dir: &tempfile::TempDir) -> Auth {
    let db = libsql::Builder::new_local(dir.path().join("test.db"))
        .build()
        .await
        .unwrap();
    let config =
        json!({"active":"test","keys":[{"id":"test","key":URL_SAFE_NO_PAD.encode([1;32])}]});
    let keys = Keyring::from_json(&config.to_string()).unwrap();
    let mut plugins = auth_core::Registry::default();
    plugins.register(crate::plugins::two_factor()).unwrap();
    Auth {
        adapter: crate::adapters::selected(),
        managed: false,
        plugins,
        identity: Settings {
            enabled: Some(settings::Enabled::new(ORIGIN, Some(keys)).unwrap()),
            captcha: None,
        },
        database: crate::storage::local(db.into()),
        origin: HeaderValue::from_static(ORIGIN),
        attempts: Arc::new(tokio::sync::Mutex::new((std::time::Instant::now(), 0))),
    }
}

#[tokio::test]
async fn current_password_required_for_internal_remaining_codes() {
    let (dir, app, db, c) = native::setup().await;
    let server = server(&dir).await;
    let mut h = HeaderMap::new();
    h.insert(header::COOKIE, c.parse().unwrap());
    let view = || server.view_backup_codes(&h, PASSWORD.into());
    let hashes = enable(&app, &c).await;
    assert_eq!(hashes.as_array().unwrap().len(), 5);
    assert!(view().await.is_err());
    let (app, _) = delivery(app);
    let rotate = || post(&app, &c, "/two-factor/generate-backup-codes", password());
    let rotated = body(rotate().await).await;
    assert_eq!(rotated["status"], true);
    let codes = rotated["backupCodes"].as_array().unwrap();
    assert_eq!(codes.len(), 10);
    let code = codes[0].as_str().unwrap();
    assert!(code.len() == 11 && &code[5..6] == "-");
    let row = db
        .query("SELECT backupCodes FROM twoFactor", ())
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert!(!row.get::<String>(0).unwrap().contains(code));
    drop(row);
    assert!(
        server
            .view_backup_codes(&HeaderMap::new(), PASSWORD.into())
            .await
            .is_err()
    );
    assert!(server.view_backup_codes(&h, "wrong".into()).await.is_err());
    let route = "/two-factor/view-backup-codes";
    assert_eq!(post(&app, &c, route, password()).await.status(), 404);
    assert!(view().await.unwrap() == rotated);
    for (v, status) in [(&hashes[0], 401), (&codes[0], 200), (&codes[0], 401)] {
        assert_eq!(
            post(&app, &c, BACKUP, json!({"code":v})).await.status(),
            status
        );
    }
    assert!(view().await.unwrap()["backupCodes"] == json!(&codes[1..]));
    let fresh = body(rotate().await).await;
    assert!(view().await.unwrap() == fresh);
    assert_eq!(
        post(&app, &c, BACKUP, json!({"code":codes[1]}))
            .await
            .status(),
        401
    );
    db.execute("UPDATE user SET banned=1", ()).await.unwrap();
    assert!(view().await.is_err());
}

use super::*;

fn hints(response: &Response) -> impl Iterator<Item = &str> {
    response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|v| {
            v.to_str()
                .ok()
                .filter(|v| v.starts_with("__Host-better-auth.last_used_login_method="))
        })
}

#[tokio::test]
async fn cookie_hint_is_written_only_for_successful_sign_in() {
    let (_dir, app, db, _) = setup().await;
    let column = db
        .query(
            "SELECT 1 FROM pragma_table_info('user') WHERE name='lastLoginMethod'",
            (),
        )
        .await
        .unwrap()
        .next()
        .await
        .unwrap();
    assert!(column.is_none());

    let login = |password| {
        post(
            &app,
            "",
            LOGIN,
            json!({"username":"fixture","password":password}),
        )
    };
    let failed = login("invalid synthetic password").await;
    assert_eq!(failed.status(), 401);
    assert_eq!(hints(&failed).count(), 0);

    let success = login(PASSWORD).await;
    assert_eq!(success.status(), 200);
    let hint = hints(&success).collect::<Vec<_>>();
    assert_eq!(
        hint,
        [
            "__Host-better-auth.last_used_login_method=username; Max-Age=2592000; Path=/; Secure; SameSite=Lax",
        ]
    );
    let session = success.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let signout = post(&app, session, "/sign-out", json!({})).await;
    assert_eq!(signout.status(), 200);
    assert_eq!(hints(&signout).count(), 0);
}

#[tokio::test]
async fn database_opt_in_records_success_despite_async_cookie_veto() {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(
        libsql::Builder::new_local(dir.path().join("method.db"))
            .build()
            .await
            .unwrap(),
    );
    let options = LastLoginOptions {
        store_in_database: true,
        before_store_cookie_async: Some(|_, _| Box::pin(async { false })),
        ..Default::default()
    };
    let app = [
        username(),
        admin(),
        organization(false),
        last_login_method_with(options),
    ]
    .into_iter()
    .fold(Builder::default().adapter(selected()), |b, p| {
        b.plugin(p).unwrap()
    })
    .build(
        db.clone(),
        Config {
            origin: ORIGIN.into(),
            factor_keyring: None,
            turnstile: None,
        },
    )
    .await
    .unwrap();
    insert_admin(
        selected(),
        &db,
        "fixture".into(),
        "test@example.test".into(),
        hash_password(PASSWORD).unwrap(),
    )
    .await
    .unwrap();

    let db = db.connect().unwrap();
    async fn recorded(db: &Connection) -> Option<String> {
        db.query("SELECT lastLoginMethod FROM user", ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap()
            .get(0)
            .unwrap()
    }
    let login = |password| {
        post(
            &app,
            "",
            "/api/auth/sign-in/username",
            json!({"username":"fixture","password":password}),
        )
    };
    assert_eq!(recorded(&db).await, None);
    assert_eq!(login("wrong synthetic password").await.status(), 401);
    assert_eq!(recorded(&db).await, None);
    let success = login(PASSWORD).await;
    assert_eq!(success.status(), 200);
    assert_eq!(hints(&success).count(), 0);
    assert_eq!(recorded(&db).await.as_deref(), Some("username"));

    let session = success.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let logout = post(&app, session, "/api/auth/sign-out", json!({})).await;
    assert_eq!(logout.status(), 200);
    assert_eq!(recorded(&db).await.as_deref(), Some("username"));
}

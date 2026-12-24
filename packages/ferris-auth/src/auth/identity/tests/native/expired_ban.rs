use super::*;

#[tokio::test]
async fn successful_standalone_session_clears_only_an_expired_ban() {
    let (_dir, app, db, old_cookie) = setup().await;
    let ban = |expires| db.execute(
        "UPDATE user SET banned=1,banReason='fixture',banExpires=? WHERE username='fixture'",
        [expires],
    );
    ban(crate::auth::now_millis() + 60_000).await.unwrap();
    let sign = |password| post(&app, "", LOGIN, json!({"username":"fixture","password":password}));
    let denied = sign(PASSWORD).await;
    assert_eq!(denied.status(), 403);
    assert!(!denied.headers().contains_key("set-cookie"));
    assert_eq!(body(denied).await["code"], "BANNED_USER");
    assert!(get(&app, &old_cookie, "/get-session").await.is_null());

    ban(1_i64).await.unwrap();
    assert_eq!(sign("incorrect synthetic password").await.status(), 401);
    let banned = db.query("SELECT banned FROM user WHERE username='fixture'", ())
        .await.unwrap().next().await.unwrap().unwrap().get::<i64>(0).unwrap();
    assert_eq!(banned, 1);
    let renewed = sign(PASSWORD).await;
    assert_eq!(renewed.status(), 200);
    assert!(renewed.headers().contains_key("set-cookie"));
    let projection = body(renewed).await;
    assert_eq!(projection["user"]["banned"], false);
    assert!(projection["user"]["banReason"].is_null());
    assert!(projection["user"]["banExpires"].is_null());
    let fields = db.query("SELECT banned,banReason,banExpires FROM user WHERE username='fixture'", ())
        .await.unwrap().next().await.unwrap().unwrap();
    assert_eq!(fields.get::<i64>(0).unwrap(), 0);
    assert_eq!(fields.get::<Option<String>>(1).unwrap(), None);
    assert_eq!(fields.get::<Option<i64>>(2).unwrap(), None);
    drop(fields);
    assert!(get(&app, &old_cookie, "/get-session").await.is_null());
}

#[tokio::test]
async fn expired_ban_cleanup_rolls_back_when_session_insert_is_ignored() {
    let (_dir, app, db, old_cookie) = setup().await;
    db.execute(
        "UPDATE user SET banned=1,banReason='fixture',banExpires=1 WHERE username='fixture'",
        (),
    )
    .await
    .unwrap();
    db.execute(
        "CREATE TRIGGER skip_session BEFORE INSERT ON session BEGIN SELECT RAISE(IGNORE); END",
        (),
    )
    .await
    .unwrap();
    let request = || post(&app, "", LOGIN, json!({"username":"fixture","password":PASSWORD}));
    let denied = request().await;
    assert_eq!(denied.status(), 401);
    assert!(!denied.headers().contains_key("set-cookie"));
    let row = db
        .query("SELECT banned,banReason,banExpires FROM user WHERE username='fixture'", ())
        .await.unwrap().next().await.unwrap().unwrap();
    assert_eq!(row.get::<i64>(0).unwrap(), 1);
    assert_eq!(row.get::<String>(1).unwrap(), "fixture");
    assert_eq!(row.get::<i64>(2).unwrap(), 1);
    drop(row);
    db.execute("DROP TRIGGER skip_session", ()).await.unwrap();
    assert_eq!(request().await.status(), 200);
    assert!(get(&app, &old_cookie, "/get-session").await.is_null());
}

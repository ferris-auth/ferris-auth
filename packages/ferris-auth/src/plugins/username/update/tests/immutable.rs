use super::*;

#[tokio::test]
async fn immutable_username_allows_normalized_same_name_and_display_changes() {
    const PATH: &str = "/api/auth/update-user";
    let (_folder, conn, app, other, cookie) = fixture::setup().await;
    let locked = app
        .clone()
        .layer(Extension(UsernameWriteOptions {
            normalize: |value| value.trim().to_ascii_lowercase(),
            validation_order: UsernameValidationOrder::AfterNormalization,
        }))
        .layer(Extension(ImmutableUsername));
    let renamed = json!({"username":" New.Name ","displayUsername":"Rejected display"});
    for value in [renamed, json!({"username":" OTHER "})] {
        let reply = request(&locked, Method::POST, PATH, &cookie, Some(value)).await;
        assert_eq!(reply.status(), 400);
        assert!(!reply.headers().contains_key("set-cookie"));
        assert_eq!(
            body(reply).await,
            json!({"code":"USERNAME_IS_IMMUTABLE","message":"Username cannot be updated"})
        );
    }
    let row = conn
        .query(
            "SELECT displayUsername FROM user WHERE username='chief'",
            (),
        )
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.get::<String>(0).unwrap(), "chief");
    drop(row); // Release the SQLite statement before the next write.

    for input in [
        json!({"username":" CHIEF "}),
        json!({"displayUsername":"Allowed display"}),
    ] {
        let reply = request(&locked, Method::POST, PATH, &cookie, Some(input)).await;
        assert_eq!(reply.status(), 200);
        assert_eq!(body(reply).await, json!({"status":true}));
    }
    let settled = request(&locked, Method::GET, "/api/auth/get-session", &cookie, None).await;
    let settled = body(settled).await;
    assert_eq!(settled["user"]["username"], "chief");
    assert_eq!(settled["user"]["displayUsername"], "Allowed display");
    let row = conn
        .query("SELECT username FROM user WHERE id=?", [other.as_str()])
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.get::<String>(0).unwrap(), "other");
    drop(row); // Release the SQLite statement before the next write.

    let reply = request(
        &app,
        Method::POST,
        PATH,
        &cookie,
        Some(json!({"username":"new.name"})),
    )
    .await;
    assert_eq!(reply.status(), 200);
    let row = conn
        .query(
            "SELECT displayUsername FROM user WHERE username='new.name'",
            (),
        )
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.get::<String>(0).unwrap(), "Allowed display");
}

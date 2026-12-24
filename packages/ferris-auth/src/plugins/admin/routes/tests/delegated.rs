use super::*;
use axum::Extension;

#[tokio::test]
async fn configured_admin_can_list_without_reading_or_changing_an_account() {
    let f = Fixture::init(true).await;
    f.db.execute("UPDATE user SET role='admin' WHERE username='chief'", ())
        .await
        .unwrap();
    f.fetch(LIST, 403).await;
    let app = f
        .app
        .clone()
        .layer(Extension(AdminReadPolicy(|role, action| {
            role == "admin" && action == AdminReadAction::List
        })));
    let call = |method, path, data| request(&app, method, path, &f.cookie, data);
    let listing = call(Method::GET, LIST, None).await;
    assert_eq!(listing.status(), 200);
    let listing = body(listing).await;
    let users = listing["users"].as_array().unwrap();
    assert!(
        users
            .iter()
            .all(|row| row.get("password").is_none() && row.get("token").is_none())
    );
    let user = users.iter().find(|row| row["username"] == "alice").unwrap();
    let target = user["id"].as_str().unwrap();

    let get = request(
        &app,
        Method::GET,
        &format!("{GET}?id={target}"),
        &f.cookie,
        None,
    )
    .await;
    assert_eq!(get.status(), 403);
    assert_eq!(body(get).await["code"], "YOU_ARE_NOT_ALLOWED_TO_GET_USER");
    let ban = call(
        Method::POST,
        "/admin/ban-user",
        Some(json!({"userId":target,"banReason":"synthetic fixture"})),
    )
    .await;
    assert_eq!(ban.status(), 403);
    assert_eq!(body(ban).await["code"], "YOU_ARE_NOT_ALLOWED_TO_BAN_USERS");
    let unchanged = body(call(Method::GET, LIST, None).await).await;
    let alice = unchanged["users"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == target)
        .unwrap();
    assert_eq!(alice["banned"], false);

    let permission = |action| {
        call(
            Method::POST,
            "/admin/has-permission",
            Some(json!({"permissions":{"user":[action]}})),
        )
    };
    for (action, allowed) in [("list", true), ("get", false), ("ban", false)] {
        let result = permission(action).await;
        assert_eq!(result.status(), 200);
        assert_eq!(body(result).await, json!({"success":allowed,"error":null}));
    }
    f.db.execute("UPDATE user SET role='user' WHERE username='chief'", ())
        .await
        .unwrap();
    assert_eq!(call(Method::GET, LIST, None).await.status(), 403);
    let forged = call(
        Method::POST,
        "/admin/has-permission",
        Some(json!({"role":"admin","permissions":{"user":["list"]}})),
    )
    .await;
    assert_eq!(body(forged).await, json!({"success":false,"error":null}));
    f.db.execute("UPDATE session SET expiresAt=1", ())
        .await
        .unwrap();
    assert_eq!(call(Method::GET, LIST, None).await.status(), 401);
    assert_eq!(permission("list").await.status(), 401);
}

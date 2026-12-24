use super::*;
use axum::Extension;

#[tokio::test]
async fn delegated_ban_matches_permission_and_protects_elevated_accounts() {
    let fixture = Fixture::init(true).await;
    let users = fixture.fetch(LIST, 200).await;
    let id = |name| {
        users["users"].as_array().unwrap().iter()
            .find(|row| row["username"] == name).unwrap()["id"].clone()
    };
    let user = id("alice");
    let other_admin = id("manager");
    let actor = id("chief");
    fixture.db.execute("UPDATE user SET role='admin' WHERE username='chief'", ())
        .await.unwrap();
    let app = fixture.app.clone().layer(Extension(AdminBanPolicy(|role| role == "admin")));
    let send = |verb, data| request(&app, Method::POST, verb, &fixture.cookie, Some(data));
    let ban = "/admin/ban-user";
    let unban = "/admin/unban-user";
    let patch = || json!({"userId":user,"banReason":"fixture"});
    let permissions = "/admin/has-permission";
    for (action, expected) in [("ban", true), ("list", false), ("set-role", false)] {
        let check = send(permissions, json!({"permissions":{"user":[action]}})).await;
        assert_eq!(check.status(), 200);
        assert_eq!(body(check).await["success"], expected);
    }
    let denied = request(&fixture.app, Method::POST, ban, &fixture.cookie, Some(patch())).await;
    assert_eq!(denied.status(), 403);
    assert_eq!(send(ban, json!({"userId":actor})).await.status(), 400);
    assert_eq!(send(ban, json!({"userId":other_admin})).await.status(), 403);
    let accepted = send(ban, patch()).await;
    assert_eq!(accepted.status(), 200);
    assert_eq!(body(accepted).await["user"]["banned"], true);
    let accepted = send(unban, json!({"userId":user})).await;
    assert_eq!(accepted.status(), 200);
    assert_eq!(body(accepted).await["user"]["banned"], false);
    assert_eq!(
        send("/admin/set-role", json!({"userId":user,"role":"superadmin"})).await.status(),
        403
    );
    fixture.db.execute("UPDATE user SET role='user' WHERE username='chief'", ())
        .await.unwrap();
    assert_eq!(send(ban, patch()).await.status(), 403);
}

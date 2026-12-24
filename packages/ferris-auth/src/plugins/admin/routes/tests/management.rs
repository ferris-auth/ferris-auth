use super::*;
const EDIT: &str = "/admin/update-user";
const SET: &str = "/admin/set-user-password";
const CAN: &str = "/admin/has-permission";

#[tokio::test]
async fn permissions_use_real_actor_and_only_supported_operations() {
    let f = Fixture::init(true).await;
    let call = |path, data| request(&f.app, Method::POST, path, &f.cookie, Some(data));
    let perms = json!({"permissions":{"user":["update","set-password"],"session":["revoke"]}});
    assert_eq!(
        body(call(CAN, perms.clone()).await).await,
        json!({"success":true,"error":null})
    );
    let invalid = json!({"permissions":{"user":["set-role","unknown"]}});
    assert_eq!(body(call(CAN, invalid).await).await["success"], false);
    let users = f.fetch(LIST, 200).await;
    let id = &users["users"][0]["id"];
    let edit = |data| call(EDIT, json!({"userId":id,"data":data}));
    for data in [
        json!({}),
        json!({"password":"bad"}),
        json!({"id":"other"}),
        json!({"role":"superadmin"}),
        json!({"image":"http://example.test"}),
    ] {
        assert_eq!(edit(data).await.status(), 400);
    }
    let info = body(edit(json!({"name":"Changed"})).await).await;
    assert_eq!(info["name"], "Changed");
    assert_eq!(info["id"], *id);
    assert!(info.get("password").is_none());
    f.db.execute("UPDATE user SET role='user' WHERE username='chief'", ())
        .await
        .unwrap();
    let mut forged = perms;
    forged["role"] = json!("superadmin");
    assert_eq!(body(call(CAN, forged).await).await["success"], false);
    assert_eq!(edit(json!({"name":"no"})).await.status(), 403);
    let data = json!({"newPassword":"synthetic password example","userId":id});
    assert_eq!(call(SET, data).await.status(), 403);
    assert_eq!(
        request(&f.app, Method::POST, CAN, "", Some(json!({})))
            .await
            .status(),
        401
    );
}

#[tokio::test]
async fn credential_insert_replace_and_revoke() {
    let f = Fixture::init(true).await;
    let uid =
        f.db.query("SELECT id FROM user WHERE username='bob'", ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap()
            .get::<String>(0)
            .unwrap();
    let call = |pw: &str| {
        request(
            &f.app,
            Method::POST,
            SET,
            &f.cookie,
            Some(json!({"userId":uid,"newPassword":pw})),
        )
    };
    let change = "new synthetic password";
    assert_eq!(call("bad").await.status(), 400);
    assert_eq!(call("first synthetic password").await.status(), 200);
    seat(&f, &uid).await;
    assert_eq!(body(call(change).await).await, json!({"status":true}));
    let result =
        f.db.query(
            "SELECT password,(SELECT count(*) FROM session WHERE userId=?1) FROM account WHERE userId=?1",
            [uid],
        )
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    let hash = result.get::<String>(0).unwrap();
    assert!(auth::credentials::verify_password(change, Some(&hash)));
    assert_eq!(result.get::<i64>(1).unwrap(), 0);
}

async fn seat(f: &Fixture, uid: &str) {
    f.db.execute("INSERT INTO member(id,userId,organizationId,role,createdAt) SELECT ?,?,organizationId,'member',1 FROM member",
        params![id(),uid]).await.unwrap();
    f.db.execute(
        "INSERT INTO session(id,userId,token,activeOrganizationId,createdAt,updatedAt,expiresAt)
         SELECT ?,userId,?,organizationId,1,1,9999999999999 FROM member WHERE userId=?",
        params![id(), cookie::digest(&cookie::random_token()), uid],
    )
    .await
    .unwrap();
}

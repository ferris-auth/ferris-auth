use super::*;
mod duration;
mod reason;

#[tokio::test]
async fn role_and_ban_lifecycle() {
    let f = Fixture::init(true).await;
    let call = |path, data| request(&f.app, Method::POST, path, &f.cookie, Some(data));
    let list = f.fetch(LIST, 200).await;
    let uid = |name: &str| {
        list["users"]
            .as_array()
            .unwrap()
            .iter()
            .find(|u| u["username"] == name)
            .unwrap()["id"]
            .clone()
    };
    let user = uid("alice");
    let chief = uid("chief");
    let change = "/admin/set-role";
    let ban = "/admin/ban-user";
    let unban = "/admin/unban-user";
    let data = json!({"userId":user});
    let role = |r: &str| json!({"role":r,"userId":user});
    assert_eq!(call(change, role("virtual")).await.status(), 400);
    assert_eq!(call(change, role("admin")).await.status(), 200);
    let r = call(ban, json!({"userId":chief})).await;
    assert_eq!(body(r).await["code"], "YOU_CANNOT_BAN_YOURSELF");
    assert_eq!(
        call(ban, json!({"userId":user,"banExpiresIn":-2})).await.status(),
        400
    );
    let r = call(
        ban,
        json!({"userId":user,"banReason":"fixture","banExpiresIn":30}),
    )
    .await;
    let locked = body(r).await;
    assert_eq!(locked["user"]["banned"], true);
    assert_eq!(locked["user"]["role"], "admin");
    assert_eq!(locked["user"]["banReason"], "fixture");
    assert!(locked["user"]["banExpires"].is_string());
    let out = body(call(unban, data.clone()).await).await;
    assert_eq!(out["user"]["banned"], false);
    assert!(out["user"]["banExpires"].is_null());
    assert!(out["user"]["banReason"].is_null());
    f.db.execute("UPDATE user SET role='admin' WHERE username='chief'", ())
        .await
        .unwrap();
    assert_eq!(call(ban, data).await.status(), 403);
    assert_eq!(call(change, role("superadmin")).await.status(), 403);
}
#[tokio::test]
async fn ban_is_atomic_with_session_revocation() {
    let f = Fixture::init(true).await;
    f.db.execute(
        "INSERT INTO member(id,userId,organizationId,role,createdAt)
        SELECT ?,u.id,m.organizationId,'member',1 FROM user u,member m WHERE u.username='bob'",
        [id()],
    )
    .await
    .unwrap();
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
    f.db.execute(
        "INSERT INTO session(id,userId,token,activeOrganizationId,createdAt,updatedAt,expiresAt)
         SELECT ?,userId,?,organizationId,1,1,9999999999999 FROM member WHERE userId=?",
        params![id(), cookie::digest(&cookie::random_token()), uid.clone()],
    )
    .await
    .unwrap();
    let send = |path| request(&f.app, Method::POST, path, &f.cookie, Some(json!({"userId":uid})));
    let list = "/admin/list-user-sessions";
    assert_eq!(
        body(send(list).await).await["sessions"].as_array().unwrap().len(),
        1
    );
    assert_eq!(send("/admin/ban-user").await.status(), 200);
    assert_eq!(body(send(list).await).await["sessions"], json!([]));
}
mod delegated_ban;

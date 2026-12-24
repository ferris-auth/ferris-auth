use super::*;
const LISTING: &str = "/admin/list-user-sessions";
const ONE: &str = "/admin/revoke-user-session";
const ALL: &str = "/admin/revoke-user-sessions";

#[tokio::test]
async fn gated_session_management() {
    let fixture = Fixture::init(true).await;
    let f = &fixture;
    let call = |path, data| request(&f.app, Method::POST, path, &f.cookie, Some(data));
    let uid = f.fetch(LIST, 200).await["users"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["username"] == "chief")
        .unwrap()["id"]
        .clone();
    let data = json!({"userId":uid});
    let sid = id();
    let token = cookie::random_token();
    f.db.execute(
        "INSERT INTO session(id,userId,token,activeOrganizationId,createdAt,updatedAt,
         expiresAt) SELECT ?,userId,?,organizationId,1,1,9999999999999 FROM member",
        params![sid.clone(), cookie::digest(&token)],
    )
    .await
    .unwrap();
    let listed = body(call(LISTING, data.clone()).await).await;
    let sessions = listed["sessions"].as_array().unwrap();
    assert_eq!(sessions.len(), 2);
    for row in sessions {
        assert!(row.get("token").is_none());
        assert_eq!(row["userId"], uid);
        assert!(row["expiresAt"].as_str().unwrap().ends_with("Z"));
    }
    for _ in 0..2 {
        assert_eq!(
            body(call(ONE, json!({"sessionToken":token})).await).await,
            json!({"success":true})
        );
    }
    assert_eq!(
        body(call(LISTING, data.clone()).await).await["sessions"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(call(ALL, data.clone()).await.status(), 200);
    assert_eq!(call(LISTING, data).await.status(), 401);
}
#[tokio::test]
async fn current_privilege_is_required_for_each_operation() {
    let f = Fixture::init(true).await;
    f.db.execute("UPDATE user SET role='user' WHERE username='chief'", ())
        .await
        .unwrap();
    for path in [LISTING, ONE, ALL] {
        let data = json!({"userId":id(),"sessionToken":"opaque"});
        let response = request(&f.app, Method::POST, path, &f.cookie, Some(data)).await;
        assert_eq!(response.status(), 403);
        assert!(
            body(response).await["code"]
                .as_str()
                .unwrap()
                .contains("USERS_SESSIONS")
        );
    }
}

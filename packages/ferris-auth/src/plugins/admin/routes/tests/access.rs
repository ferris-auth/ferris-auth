use super::*;

#[tokio::test]
async fn plugin_off() {
    let f = Fixture::init(false).await;
    for p in [GET, LIST] {
        assert_eq!(
            request(&f.app, Method::GET, p, &f.cookie, None)
                .await
                .status(),
            404
        );
    }
}
#[tokio::test]
async fn global_role_required_even_for_owner() {
    let f = Fixture::init(true).await;
    f.fetch(LIST, 200).await;
    for role in ["admin", "user"] {
        f.db.execute("UPDATE user SET role=? WHERE username='chief'", [role])
            .await
            .unwrap();
        assert_eq!(
            f.fetch(LIST, 403).await["code"],
            "YOU_ARE_NOT_ALLOWED_TO_LIST_USERS"
        );
        let result = f.fetch(&format!("{GET}?id={}", id()), 403).await;
        assert_eq!(result["code"], "YOU_ARE_NOT_ALLOWED_TO_GET_USER");
    }
}
#[tokio::test]
async fn lost_authority() {
    for statement in [
        "DELETE FROM session",
        "UPDATE session SET expiresAt=1",
        "UPDATE user SET banned=1",
        "DELETE FROM member",
    ] {
        let f = Fixture::init(true).await;
        f.fetch(LIST, 200).await;
        f.db.execute(statement, ()).await.unwrap();
        f.fetch(LIST, 401).await;
        f.fetch(&format!("{GET}?id={}", id()), 401).await;
    }
}
#[tokio::test]
async fn virtual_rejected() {
    let f = Fixture::init(true).await;
    let virtual_id = id();
    f.db.execute(
        "INSERT INTO user(id,name,email,role,createdAt,updatedAt)
       VALUES(?,'robot','robot@example.invalid','virtual',1,1)",
        [virtual_id.as_str()],
    )
    .await
    .unwrap();
    f.db.execute(
        "INSERT INTO member(id,userId,organizationId,role,createdAt)
        SELECT ?,?,organizationId,'member',1 FROM auth_install",
        params![id(), virtual_id.as_str()],
    )
    .await
    .unwrap();
    let attempt =
        f.db.execute(
            "INSERT INTO session(id,userId,token,activeOrganizationId,createdAt,
        updatedAt,expiresAt) SELECT ?,?,?,organizationId,1,1,9999999999999 FROM auth_install",
            params![id(), virtual_id, cookie::digest(&cookie::random_token())],
        )
        .await;
    assert!(attempt.is_err());
    assert_eq!(
        request(&f.app, Method::GET, LIST, "", None).await.status(),
        401
    );
}

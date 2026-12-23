mod common;
use common::*;

#[tokio::test]
async fn rejoin_does_not_restore_access() {
    let f = setup().await;
    let db = &f.db;
    let path = "/api-key/create";
    let key = call(
        db,
        &f.member,
        path,
        json!({"name":"Test","configId":"user"}),
    )
    .await
    .unwrap();
    let raw = key["key"].as_str().unwrap();
    let verify = || verify_key(db, raw, "user", &f.org, "workspace", "read");
    verify().await.unwrap();
    let del = json!({"configId":"user","keyId":key["id"]});
    assert_eq!(
        call(db, &f.owner, "/api-key/delete", del)
            .await
            .unwrap_err()
            .status,
        404
    );
    let body = json!({"memberIdOrEmail":f.mid});
    let remove = "/organization/remove-member";
    assert!(call(db, &f.member, remove, body.clone()).await.is_err());
    call(db, &f.admin, remove, body).await.unwrap();
    assert!(verify().await.is_err());
    db.execute(
        "INSERT INTO member(id,userId,organizationId,role,createdAt)
       VALUES(?,?,?,'member',1)",
        params![id(), f.user, f.org.as_str()],
    )
    .await
    .unwrap();
    assert_eq!(verify().await.unwrap_err().code, "KEY_DISABLED");
    assert_eq!(
        call(db, &f.member, "/organization/list", json!({}))
            .await
            .unwrap_err()
            .status,
        401
    );
}
#[tokio::test]
async fn session_and_scope_guards() {
    let f = setup().await;
    let db = &f.db;
    let path = "/organization/list-teams";
    assert_eq!(
        call(db, &f.member, path, json!({"organizationId":id()}))
            .await
            .unwrap_err()
            .status,
        403
    );
    db.execute(
        "UPDATE session SET expiresAt=1 WHERE id=?",
        [f.member.as_str()],
    )
    .await
    .unwrap();
    assert_eq!(
        call(db, &f.member, path, json!({}))
            .await
            .unwrap_err()
            .status,
        401
    );
    db.execute("UPDATE user SET banned=1", ()).await.unwrap();
    assert_eq!(
        call(db, &f.owner, path, json!({}))
            .await
            .unwrap_err()
            .status,
        401
    );
}

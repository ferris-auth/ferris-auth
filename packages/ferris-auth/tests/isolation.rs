mod common;
use common::*;
#[tokio::test]
async fn key_id_never_authorizes_another_organization() {
    let f = setup().await;
    let db = &f.db;
    let org = provision(db, &f.user, "Another", "another").await.unwrap();
    let foreign = id();
    db.execute(
        "INSERT INTO session(id,userId,activeOrganizationId,token,createdAt,updatedAt,expiresAt)
        VALUES(?,?,?,?,1,1,9999999999999)",
        params![foreign.as_str(), f.user, org["id"].as_str().unwrap(), id()],
    )
    .await
    .unwrap();
    let scope = json!({"configId":"organization","organizationId":f.org});
    let mut creation = scope.clone();
    creation["name"] = json!("fixture");
    let v = call(db, &f.owner, "/api-key/create", creation)
        .await
        .unwrap();
    let b = json!({"configId":"organization","keyId":v["id"]});
    let delete = "/api-key/delete";
    assert_eq!(
        call(db, &foreign, delete, b.clone())
            .await
            .unwrap_err()
            .status,
        404
    );
    assert_eq!(
        call(db, &f.admin, delete, b.clone())
            .await
            .unwrap_err()
            .status,
        403
    );
    assert_eq!(
        call(db, &f.owner, delete, b).await.unwrap(),
        json!({"success":true})
    );
    assert_eq!(
        call(db, &f.owner, "/api-key/list", scope).await.unwrap(),
        json!({"apiKeys":[],"total":0})
    );
}

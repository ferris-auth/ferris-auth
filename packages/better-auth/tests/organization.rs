mod common;
use common::*;
#[tokio::test]
async fn creation_and_default_team() {
    let f = setup().await;
    let db = &f.db;
    let list = call(db, &f.owner, "/organization/list", json!({}))
        .await
        .unwrap();
    assert_eq!(list[0]["id"], f.org);
    assert_eq!(uuid::Uuid::parse_str(&f.org).unwrap().get_version_num(), 7);
    assert_eq!(
        call(db, &f.owner, "/organization/create", json!({}))
            .await
            .unwrap_err()
            .status,
        403
    );
    assert_eq!(
        provision(db, &f.user, "Other", "example")
            .await
            .unwrap_err()
            .code,
        "ORGANIZATION_ALREADY_EXISTS"
    );
    let teams = call(db, &f.member, "/organization/list-teams", json!({}))
        .await
        .unwrap();
    assert_eq!(teams[0]["name"], "Example");
    assert_eq!(teams.as_array().unwrap().len(), 1);
}
#[tokio::test]
async fn scoped_management() {
    let f = setup().await;
    let db = &f.db;
    let path = "/organization/create-team";
    assert_eq!(
        call(db, &f.member, path, json!({"name":"Test"}))
            .await
            .unwrap_err()
            .status,
        403
    );
    let t = call(db, &f.admin, path, json!({"name":"Test"}))
        .await
        .unwrap();
    let body = json!({"teamId":t["id"],"userId":f.user});
    let add = "/organization/add-team-member";
    let first = call(db, &f.admin, add, body.clone()).await.unwrap();
    assert!(first.get("membershipKey").is_none());
    assert_eq!(first, call(db, &f.admin, add, body.clone()).await.unwrap());
    assert_eq!(
        call(db, &f.member, add, body.clone())
            .await
            .unwrap_err()
            .status,
        403
    );
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use sha2::{Digest, Sha256};
    let key = URL_SAFE_NO_PAD.encode(Sha256::digest(json!([t["id"], f.user]).to_string()));
    let actual = db
        .query(
            "SELECT membershipKey FROM teamMember WHERE teamId=? AND userId=?",
            libsql::params![t["id"].as_str().unwrap(), f.user.clone()],
        )
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(actual.get::<String>(0).unwrap(), key);
    let q = "SELECT memberCount FROM team WHERE name='Test'";
    assert_eq!(
        db.query(q, ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap()
            .get::<i64>(0)
            .unwrap(),
        1
    );
    let remove = "/organization/remove-team-member";
    call(db, &f.owner, remove, body).await.unwrap();
    assert_eq!(
        db.query(q, ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap()
            .get::<i64>(0)
            .unwrap(),
        0
    );
    let update = "/organization/update-team";
    let changed = call(
        db,
        &f.admin,
        update,
        json!({"teamId":t["id"],"data":{"name":"New"}}),
    )
    .await
    .unwrap();
    assert_eq!(changed["name"], "New");
    let foreign = provision(db, &f.user, "Foreign", "foreign").await.unwrap();
    let team = db
        .query(
            "SELECT id FROM team WHERE organizationId=?",
            [foreign["id"].as_str().unwrap()],
        )
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap()
        .get::<String>(0)
        .unwrap();
    assert_eq!(
        call(db, &f.admin, add, json!({"teamId":team,"userId":f.user}))
            .await
            .unwrap_err()
            .code,
        "TEAM_NOT_FOUND"
    );
    assert_eq!(
        call(db, &f.admin, add, json!({"teamId":t["id"],"userId":id()}))
            .await
            .unwrap_err()
            .code,
        "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION"
    );
}

mod common;
use common::*;
#[tokio::test]
async fn teams_are_optional() {
    let f = setup().await;
    let plugin = ferris_auth::plugins::organization::Organization::default();
    let org = plugin
        .provision(&f.db, &f.user, "Second", "second")
        .await
        .unwrap();
    let total =
        f.db.query(
            "SELECT count(*) FROM team WHERE organizationId=?",
            [org["id"].as_str().unwrap()],
        )
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(total.get::<i64>(0).unwrap(), 0);
    for p in ["/organization/list-teams", "/organization/create-team"] {
        assert_eq!(
            plugin
                .call(&f.db, &f.owner, p, json!({"name":"Blocked"}))
                .await
                .unwrap_err()
                .status,
            404
        );
    }
}
#[tokio::test]
async fn list_guards() {
    let f = setup().await;
    let db = &f.db;
    let list = call(db, &f.member, "/organization/list-members", json!({}))
        .await
        .unwrap();
    assert_eq!(list["total"], 3);
    let teams = call(db, &f.owner, "/organization/list-teams", json!({}))
        .await
        .unwrap();
    let query = json!({"teamId":teams[0]["id"]});
    let path = "/organization/list-team-members";
    assert_eq!(
        call(db, &f.member, path, query.clone())
            .await
            .unwrap_err()
            .code,
        "USER_IS_NOT_A_MEMBER_OF_THE_TEAM"
    );
    let seats = call(db, &f.owner, path, query).await.unwrap();
    assert!(seats[0].get("membershipKey").is_none());
    assert!(
        call(
            db,
            &f.member,
            "/organization/set-active",
            json!({"organizationId":null})
        )
        .await
        .is_err()
    );
}

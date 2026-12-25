use super::*;

#[tokio::test]
async fn lifecycle_server_addition() {
    let (_d, app, db, c) = native::setup().await;
    let me = get(&app, &c, "/get-session").await;
    let sid = me["session"]["id"].as_str().unwrap();
    let create = json!({"name":"X","slug":"abc"});
    assert_eq!(post(&app, &c, NEW, create).await.status(), 403);
    let home = &me["session"]["activeOrganizationId"];
    let target = json!({"organizationId":home});
    let r = post(&app, &c, DELETE, target).await;
    assert_eq!(body(r).await["code"], "ORGANIZATION_DELETION_DISABLED");
    let person = json!({"name":"Reader","email":"reader@example.test","data":{"username":"test.reader"}});
    let r = post(&app, &c, "/admin/create-user", person).await;
    let user = body(r).await["user"]["id"].clone();
    assert!(user.is_string());
    let team = body(post(&app, &c, "/organization/create-team", json!({"name":"Test"})).await).await;
    let service = Organization::configured(options());
    let mut b = json!({"userId":user,"role":"member","organizationId":home,"teamId":team["id"]});
    let path = "/organization/add-member";
    assert_eq!(post(&app, &c, path, b.clone()).await.status(), 404);
    let limit = Organization::configured(OrganizationOptions {
        membership_limit: 1,
        ..options()
    });
    let denied = limit
        .add_member_with(selected(), &db, sid, b.clone())
        .await
        .unwrap_err();
    assert_eq!(denied.code, "ORGANIZATION_MEMBERSHIP_LIMIT_REACHED");
    let add = |input| service.add_member_with(selected(), &db, sid, input);
    b["teamId"] = json!(uuid::Uuid::now_v7().to_string());
    assert_eq!(add(b.clone()).await.unwrap_err().code, "TEAM_NOT_FOUND");
    b["teamId"] = team["id"].clone();
    db.execute_batch(
        "CREATE TRIGGER skip_seat BEFORE INSERT ON teamMember BEGIN SELECT RAISE(IGNORE); END;",
    )
    .await
    .unwrap();
    assert!(add(b.clone()).await.is_err());
    assert_eq!(get(&app, &c, "/organization/list-members").await["total"], 1);
    db.execute_batch("DROP TRIGGER skip_seat").await.unwrap();
    let row = add(b.clone()).await.unwrap();
    assert_eq!(row["userId"], user);
    let duplicate = add(b.clone()).await.unwrap_err();
    assert_eq!(duplicate.status, 400);
    assert_eq!(duplicate.code, "USER_IS_ALREADY_A_MEMBER_OF_THIS_ORGANIZATION");
    assert_eq!(duplicate.message(), "User is already a member of this organization");
    assert_eq!(get(&app, &c, "/organization/list-members").await["total"], 2);
    let stale = service
        .add_member_with(selected(), &db, "stale", b)
        .await
        .unwrap_err();
    assert_eq!(stale.status, 401);
}

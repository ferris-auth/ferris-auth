use super::*;

#[tokio::test]
async fn directory_contract() {
    let (_d, app, db, jar) = native::setup().await;
    let read = |path| get(&app, &jar, path);
    let write = |path, data| post(&app, &jar, path, data);
    let who = read("/organization/get-active-member").await;
    assert_eq!(who["role"], "owner");
    let org = who["organizationId"].as_str().unwrap();
    let role = read("/organization/get-active-member-role").await;
    assert_eq!(role, json!({"role":"owner"}));
    let members = read("/organization/list-members?limit=1").await;
    assert_eq!(members, json!({"members":[who],"total":1}));
    let r = request(
        &app,
        Method::GET,
        "/organization/list-members?organizationId=other",
        &jar,
        None,
    )
    .await;
    assert_eq!(r.status(), 403);
    let r = write("/organization/check-slug", json!({"slug":"unused"})).await;
    assert_eq!(body(r).await, json!({"status":true}));
    let create = "/organization/create-team";
    let team = body(write(create, json!({"name":"First"})).await).await;
    let another = body(write(create, json!({"name":"Second"})).await).await;
    let tid = team["id"].as_str().unwrap();
    let member = json!({"teamId":tid,"userId":who["userId"]});
    let added = write("/organization/add-team-member", member).await;
    assert_eq!(added.status(), 200);
    let seats = get(
        &app,
        &jar,
        &format!("/organization/list-team-members?teamId={tid}"),
    )
    .await;
    assert_eq!(seats[0]["userId"], who["userId"]);
    assert!(seats[0].get("membershipKey").is_none());
    assert_eq!(read("/organization/list-user-teams").await[0]["id"], tid);
    db.execute(
        "INSERT INTO invitation(id,organizationId,email,role,teamId,status,expiresAt,createdAt,inviterId)
      VALUES(?,?,'example@example.invalid','member',?,'pending',9999999999999,1,?)",
        libsql::params![
            uuid::Uuid::now_v7().to_string(),
            org,
            tid,
            who["userId"].as_str().unwrap()
        ],
    )
    .await
    .unwrap();
    let detail=read("/organization/get-organization").await;
    assert_eq!(detail["id"],org);
    let full=read("/organization/get-full-organization?membersLimit=1").await;
    assert_eq!(full["members"][0]["id"],who["id"]);
    assert_eq!(full["teams"].as_array().unwrap().len(),2);
    let basic = read("/organization/list-teams").await;
    for (list, detail) in basic.as_array().unwrap().iter().zip(full["teams"].as_array().unwrap()) {
        assert!(list.get("memberCount").is_none());
        let count = if list["id"] == tid { 1 } else { 0 };
        assert_eq!(detail["id"], list["id"]);
        assert_eq!(detail["memberCount"], count);
    }
    let listed=read("/organization/list-invitations").await;
    assert_eq!(listed[0]["teamId"],tid);
    assert_eq!(full["invitations"],listed);
    let perms=json!({"permissions":{"team":["update"]}});
    let answer=write("/organization/has-permission",perms).await;
    assert_eq!(body(answer).await,json!({"success":true,"error":null}));
    let remove = "/organization/remove-team";
    assert_eq!(write(remove, json!({"teamId":tid})).await.status(), 200);
    let row = db
        .query("SELECT teamId FROM invitation", ())
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert!(row.get::<Option<String>>(0).unwrap().is_none());
    drop(row);
    assert_eq!(read("/organization/list-user-teams").await, json!([]));
    let r = write(remove, json!({"teamId":another["id"]})).await;
    assert_eq!(body(r).await["code"], "UNABLE_TO_REMOVE_LAST_TEAM");
    let path = "/organization/list-members";
    assert_eq!(request(&app, Method::GET, path, "", None).await.status(), 401);
}

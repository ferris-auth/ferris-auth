use super::*;
pub(super) async fn check(app: &Router, c: &str) {
    let available = json!({"username":"FIXTURE"});
    let result = send(app, "", "is-username-available", available, 200).await.0;
    assert_eq!(result, json!({"available":false}));
    let who = send(app, c, "organization/get-active-member", Value::Null, 200)
        .await
        .0;
    let id = &who["userId"];
    assert_eq!(who["role"], "owner");
    let allowed=json!({"permissions":{"session":["list","revoke"]}});
    let response=send(app,c,"admin/has-permission",allowed,200).await.0;
    assert_eq!(response,json!({"success":true,"error":null}));
    let edit=json!({"userId":id,"data":{"name":"Synthetic Profile"}});
    let user=send(app,c,"admin/update-user",edit,200).await.0;
    assert_eq!(user["name"],"Synthetic Profile");
    let create=json!({"name":"Test Reader","email":"test2@example.test","data":{"username":"NEW.READER"}});
    let out=send(app,c,"admin/create-user",create.clone(),200).await.0;
    assert_eq!(out["user"]["username"],"new.reader");
    send(app,c,"admin/create-user",create,400).await;
    for secret in ["example password 00001","example password 00002"] {
        let body=json!({"userId":out["user"]["id"],"newPassword":secret});
        let ok=send(app,c,"admin/set-user-password",body,200).await.0;
        assert_eq!(ok["status"],true);
        let login=json!({"username":"new.reader","password":secret});
        send(app,"","sign-in/username",login,401).await;
    }
    let full=send(app,c,"organization/get-full-organization?membersLimit=1",Value::Null,200).await.0;
    assert_eq!(full["members"][0]["userId"],*id);
    assert_eq!(full["invitations"],json!([]));
    assert_eq!(full["teams"][0]["name"],"Group");
    let query=json!({"permissions":{"organization":["delete"]}});
    let allowed=send(app,c,"organization/has-permission",query,200).await.0;
    assert_eq!(allowed,json!({"success":true,"error":null}));
    let select=json!({"organizationId":who["organizationId"]});
    send(app,c,"organization/set-active",select,200).await;
    send(app,c,"organization/set-active",json!({"organizationId":"not-a-member"}),403).await;
    let leave=json!({"organizationId":who["organizationId"]});
    send(app,c,"organization/leave",leave,400).await;
    let role=json!({"memberId":who["id"],"role":"admin"});
    send(app,c,"organization/update-member-role",role,400).await;
    let sessions = send(app, c, "admin/list-user-sessions", json!({"userId":id}), 200)
        .await
        .0;
    assert!(!sessions["sessions"].as_array().unwrap().is_empty());
    assert!(sessions["sessions"][0].get("token").is_none());
    let none = json!({"userId":uuid::Uuid::now_v7().to_string()});
    for path in ["admin/ban-user", "admin/unban-user"] {
        send(app, c, path, none.clone(), 404).await;
    }
    send(
        app,
        c,
        "admin/set-role",
        json!({"userId":none["userId"],"role":"admin"}),
        404,
    )
    .await;
    let extra = send(app, c, "organization/create-team", json!({"name":"Extra"}), 200)
        .await
        .0;
    send(
        app,
        c,
        "organization/add-team-member",
        json!({"teamId":extra["id"],"userId":id}),
        200,
    )
    .await;
    let teams = send(app, c, "organization/list-user-teams", Value::Null, 200)
        .await
        .0;
    assert_eq!(teams[0]["id"], extra["id"]);
    send(
        app,
        c,
        "organization/remove-team",
        json!({"teamId":extra["id"]}),
        200,
    )
    .await;
    send(
        app,
        c,
        "organization/remove-member",
        json!({"memberIdOrEmail":"other@example.invalid"}),
        400,
    )
    .await;
}

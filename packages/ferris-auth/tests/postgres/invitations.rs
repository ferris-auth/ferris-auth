use super::*;
use ferris_auth::plugins::organization::Organization;
use sea_orm::{DbBackend, Statement};

pub(super) async fn check(app: &Router, c: &str, other: &str, db: &Postgres) {
    let email = "invitee@example.test";
    let new = json!({"name":"Invitee","email":email,"password":PASSWORD,"data":{"username":"invitee"}});
    let account = send(app, c, "admin/create-user", new, 200).await.0;
    let me = send(app, c, "get-session", Value::Null, 200).await.0;
    let sid = me["session"]["id"].as_str().unwrap();
    let conn = db.connection().unwrap();
    let row = json!({"userId":account["user"]["id"],"role":"member"});
    let svc = Organization::configured(OrganizationOptions {
        teams: true,
        ..Default::default()
    });
    svc.add_member_with(SeaOrmAdapter.into(), &conn, sid, row)
        .await
        .unwrap();

    let login = json!({"username":"invitee","password":PASSWORD});
    let (_, cookie) = send(app, "", "sign-in/username", login, 200).await;
    let teams = send(app, other, "organization/list-teams", Value::Null, 200)
        .await
        .0;
    let data = json!({"email":email,"role":"member","teamId":teams[0]["id"]});
    let create = "organization/invite-member";
    let i = send(app, other, create, data.clone(), 200).await.0;
    send(app, other, create, data.clone(), 400).await;
    let act = json!({"invitationId":i["id"]});
    send(app, other, "organization/cancel-invitation", act, 200).await;
    let i = send(app, other, create, data, 200).await.0;
    let accept = "organization/accept-invitation";
    let act = json!({"invitationId":i["id"]});
    send(app, &cookie, accept, act.clone(), 403).await;
    let q = r#"UPDATE "user" SET "emailVerified"=true WHERE email='invitee@example.test'"#;
    assert_eq!(
        conn.execute_pg(Statement::from_string(DbBackend::Postgres, q))
            .await
            .unwrap(),
        1
    );
    let inbox = send(
        app,
        &cookie,
        "organization/list-user-invitations",
        Value::Null,
        200,
    )
    .await
    .0;
    assert_eq!(inbox[0]["id"], i["id"]);
    let answer = send(app, &cookie, accept, act.clone(), 200).await.0;
    assert_eq!(answer["invitation"]["status"], "accepted");
    send(app, &cookie, accept, act, 400).await;
    let mine = send(app, &cookie, "organization/list-user-teams", Value::Null, 200)
        .await
        .0;
    assert_eq!(mine[0]["id"], teams[0]["id"]);
    let me = send(app, &cookie, "get-session", Value::Null, 200).await.0;
    assert_eq!(me["session"]["activeTeamId"], teams[0]["id"]);
    let set = "organization/set-active-team";
    send(app, &cookie, set, json!({"teamId":null}), 200).await;
    send(app, &cookie, set, json!({"teamId":teams[0]["id"]}), 200).await;
    let seat = json!({"teamId":teams[0]["id"],"userId":me["user"]["id"]});
    let over = json!({"role":"member","teamId":teams[0]["id"],"email":"extra@example.test"});
    send(app, other, create, over, 403).await;
    send(app, other, "organization/add-team-member", seat.clone(), 200).await;
    send(app, other, "organization/remove-team-member", seat.clone(), 200).await;
    send(app, other, "organization/remove-team-member", seat, 400).await;
    let me = send(app, &cookie, "get-session", Value::Null, 200).await.0;
    assert!(me["session"]["activeTeamId"].is_null());
    assert!(me["user"]["id"].is_string());
    send(app, &cookie, set, json!({"teamId":teams[0]["id"]}), 403).await;
    let drop = json!({"memberIdOrEmail":email});
    send(app, c, "organization/remove-member", drop, 200).await;
}

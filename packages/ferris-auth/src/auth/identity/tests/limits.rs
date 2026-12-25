use super::*;
use crate::adapters::selected;
use crate::plugins::{OrganizationOptions, organization::Organization};
const CREATE: &str = "/organization/create-team";
const ADD: &str = "/organization/add-team-member";
const REMOVE: &str = "/organization/remove-team-member";

#[tokio::test]
async fn team_limits_and_idempotence() {
    let options = OrganizationOptions {
        teams: true,
        maximum_teams: Some(1),
        maximum_members_per_team: Some(1),
        allow_removing_all_teams: true,
        ..Default::default()
    };
    let (_dir, app, db, c) = native::configured(options).await;
    let send = |p, v| post(&app, &c, p, v);
    let me = get(&app, &c, "/get-session").await;
    let sid = me["session"]["id"].as_str().unwrap();
    let team = body(send(CREATE, json!({"name":"Solo"})).await).await;
    let duplicate = send(CREATE, json!({"name":"solo"})).await;
    assert_eq!(body(duplicate).await["code"], "TEAM_NAME_ALREADY_EXISTS");
    let over = send(CREATE, json!({"name":"Second"})).await;
    assert_eq!(
        body(over).await["code"],
        "YOU_HAVE_REACHED_THE_MAXIMUM_NUMBER_OF_TEAMS"
    );
    let id = team["id"].as_str().unwrap();
    let seat = json!({"teamId":id,"userId":me["user"]["id"]});
    let created = body(send(ADD, seat.clone()).await).await;
    assert!(created["id"].is_string());
    assert_eq!(body(send(ADD, seat.clone()).await).await, created);
    let invite = json!({"email":"invitee@example.test","role":"member","teamId":id});
    let r = send("/organization/invite-member", invite).await;
    assert_eq!(body(r).await["code"], "TEAM_MEMBER_LIMIT_REACHED");
    let user = json!({"name":"Two","email":"two@example.test","data":{"username":"test.two"}});
    let two = body(send("/admin/create-user", user).await).await;
    let new = json!({"role":"member","userId":two["user"]["id"],"teamId":id});
    let service = Organization::configured(options);
    let e = service
        .add_member_with(selected(), &db, sid, new.clone())
        .await
        .unwrap_err();
    assert_eq!(e.code, "TEAM_MEMBER_LIMIT_REACHED");
    assert_eq!(get(&app, &c, "/organization/list-members").await["total"], 1);
    let mut scoped = new.clone();
    scoped.as_object_mut().unwrap().remove("teamId");
    service
        .add_member_with(selected(), &db, sid, scoped)
        .await
        .unwrap();
    assert_eq!(send(ADD, new.clone()).await.status(), 403);
    assert_eq!(send(REMOVE, seat.clone()).await.status(), 200);
    let missing = body(send(REMOVE, seat).await).await;
    assert_eq!(missing["code"], "USER_IS_NOT_A_MEMBER_OF_THE_TEAM");
    assert_eq!(send(ADD, new).await.status(), 200);
    let list = get(&app, &c, "/organization/list-teams").await;
    assert_eq!(list, json!([team]));
    let remove = send("/organization/remove-team", json!({"teamId":id})).await;
    assert_eq!(remove.status(), 200);
    assert_eq!(get(&app, &c, "/organization/list-teams").await, json!([]));
}

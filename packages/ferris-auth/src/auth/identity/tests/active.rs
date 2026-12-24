use super::*;
use crate::plugins::OrganizationOptions;
const SET: &str = "/organization/set-active-team";
const SESSION: &str = "/get-session";
const ROLES: &str = "/organization/list-team-members";

#[tokio::test]
async fn active_team_is_explicit() {
    let (_dir, app, _, jar) = native::setup().await;
    assert_eq!(post(&app, &jar, SET, json!({})).await.status(), 404);
    use crate::plugins::*;
    let builder = crate::Builder::default()
        .plugin(organization_with(OrganizationOptions {
            active_teams: true,
            ..Default::default()
        }))
        .unwrap();
    let cfg = crate::Config {
        origin: ORIGIN.into(),
        factor_keyring: None,
        turnstile: None,
    };
    assert!(builder.validate(&cfg).is_err());
}

async fn setup_active() -> (tempfile::TempDir, Router, Connection, String) {
    native::configured(OrganizationOptions {
        teams: true,
        active_teams: true,
        allow_user_to_create_organization: true,
        ..Default::default()
    })
    .await
}

#[tokio::test]
async fn active_team_guards() {
    let (_dir, app, db, jar) = setup_active().await;
    let send = |p, b| post(&app, &jar, p, b);
    let session = || get(&app, &jar, SESSION);
    let me = session().await;
    for input in [json!({}), json!({"teamId":""})] {
        let no_selection = send(SET, input).await;
        assert_eq!(no_selection.status(), 200);
        assert_eq!(body(no_selection).await, Value::Null);
    }
    assert_eq!(send(SET, json!({"teamId":" "})).await.status(), 400);
    assert!(session().await["session"]["activeTeamId"].is_null());
    let uid = &me["user"]["id"];
    let create = json!({"name":"Board"});
    let team = body(send("/organization/create-team", create).await).await;
    let target = json!({"teamId":team["id"]});
    assert_eq!(send(SET, target.clone()).await.status(), 403);
    assert!(session().await["session"]["activeTeamId"].is_null());
    let add = json!({"userId":uid,"teamId":team["id"]});
    assert_eq!(send("/organization/add-team-member", add.clone()).await.status(), 200);
    assert_eq!(body(send(SET, target.clone()).await).await["id"], team["id"]);
    assert_eq!(body(send(SET, json!({})).await).await["name"], "Board");
    let blank = send(SET, json!({"teamId":""})).await;
    assert_eq!(blank.status(), 200);
    assert_eq!(body(blank).await["id"], team["id"]);
    assert_eq!(get(&app, &jar, ROLES).await[0]["userId"], *uid);
    assert_eq!(session().await["session"]["activeTeamId"], team["id"]);
    let deny = send("/organization/remove-team", target.clone()).await;
    assert_eq!(deny.status(), 403);
    assert!(body(send(SET, json!({"teamId":null})).await).await.is_null());
    assert!(session().await["session"]["activeTeamId"].is_null());
    assert_eq!(send(SET, target.clone()).await.status(), 200);
    db.execute("DELETE FROM teamMember WHERE userId=?", [uid.as_str().unwrap()])
        .await
        .unwrap();
    let cleared = session().await;
    assert_eq!(cleared["user"]["id"], *uid);
    assert!(cleared["session"]["activeTeamId"].is_null());
    let empty = send(SET, json!({"teamId":""})).await;
    assert_eq!(empty.status(), 200);
    assert_eq!(body(empty).await, Value::Null);
    assert_eq!(send(SET, target.clone()).await.status(), 403);
    assert_eq!(send("/organization/add-team-member", add).await.status(), 200);
    assert!(session().await["session"]["activeTeamId"].is_null());
    assert_eq!(send(SET, target).await.status(), 200);
    let invalid = uuid::Uuid::now_v7().to_string();
    db.execute("UPDATE session SET activeTeamId=?", [invalid])
        .await
        .unwrap();
    assert!(session().await.is_null());
}
mod scope;

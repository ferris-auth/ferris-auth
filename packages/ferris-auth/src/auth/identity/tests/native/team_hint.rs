use super::*;
use crate::plugins::organization::Organization;
#[path = "team_hint_denials.rs"]
mod denials;

const SET: &str = "/organization/set-active-team";
const LIST: &str = "/organization/list-team-members";
const SESSION: &str = "/get-session";

#[tokio::test]
async fn revoked_team_hint_cannot_supply_authority() {
    let options = OrganizationOptions {
        teams: true,
        active_teams: true,
        ..Default::default()
    };
    let (_dir, app, db, owner) = fixtures::advisory_fixture(options).await;
    let owner_state = get(&app, &owner, SESSION).await;
    let added = post(
        &app,
        &owner,
        "/admin/create-user",
        json!({
            "name":"Seat holder", "email":"hint@example.test", "password":PASSWORD,
            "data":{"username":"holder"}
        }),
    )
    .await;
    assert_eq!(added.status(), 200);
    let user = body(added).await["user"]["id"].clone();
    Organization::configured(options)
        .add_member_with(
            selected(),
            &db,
            owner_state["session"]["id"].as_str().unwrap(),
            json!({"userId":user,"role":"member"}),
        )
        .await
        .unwrap();
    let team = post(
        &app,
        &owner,
        "/organization/create-team",
        json!({"name":"Advisory"}),
    )
    .await;
    assert_eq!(team.status(), 200);
    let team = body(team).await["id"].clone();
    let seat = json!({"teamId":team,"userId":user});
    assert_eq!(
        post(&app, &owner, "/organization/add-team-member", seat.clone())
            .await
            .status(),
        200
    );
    let login = post(
        &app,
        "",
        LOGIN,
        json!({"username":"holder","password":PASSWORD}),
    )
    .await;
    assert_eq!(login.status(), 200);
    let jar = login.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let target = json!({"teamId":team});
    assert_eq!(post(&app, jar, SET, target.clone()).await.status(), 200);
    assert_eq!(get(&app, jar, LIST).await.as_array().unwrap().len(), 1);
    let removed = post(
        &app,
        &owner,
        "/organization/remove-team-member",
        seat.clone(),
    )
    .await;
    assert_eq!(removed.status(), 200);
    assert_eq!(
        body(removed).await,
        json!({"message":"Team member removed successfully."})
    );
    let visible = get(&app, jar, SESSION).await;
    let sid = visible["session"]["id"].as_str().unwrap();
    assert_eq!(visible["session"]["activeTeamId"], team);
    assert!(effective(&db, sid).await.is_none());
    denials::assert_scope_denied(&app, jar, &team, target).await;
    let repeat = post(
        &app,
        &owner,
        "/organization/remove-team-member",
        seat.clone(),
    )
    .await;
    assert_eq!(repeat.status(), 400);
    assert_eq!(
        get(&app, jar, SESSION).await["session"]["activeTeamId"],
        team
    );
    assert_eq!(
        post(&app, &owner, "/organization/add-team-member", seat)
            .await
            .status(),
        200
    );
    assert_eq!(get(&app, jar, LIST).await.as_array().unwrap().len(), 1);
    assert!(effective(&db, sid).await.is_none());
    assert_eq!(
        post(&app, jar, SET, json!({"teamId":null})).await.status(),
        200
    );
    assert!(get(&app, jar, SESSION).await["session"]["activeTeamId"].is_null());
    assert!(
        body(post(&app, jar, SET, json!({"teamId":""})).await)
            .await
            .is_null()
    );
}

async fn effective(db: &Connection, session: &str) -> Option<String> {
    db.query("SELECT activeTeamId FROM session WHERE id=?", [session])
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap()
        .get(0)
        .unwrap()
}

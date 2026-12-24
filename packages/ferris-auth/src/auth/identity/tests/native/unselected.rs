use super::*;
use crate::{auth::users, plugins::organization::Organization, storage::Source};
use axum::http::{HeaderMap, header::COOKIE};
use libsql::params;

#[tokio::test]
async fn unselected_read_cannot_authorize_organization_scope() {
    let (_dir, app, db, owner) = setup().await;
    let added = post(
        &app,
        &owner,
        "/admin/create-user",
        json!({"name":"Reader","email":"unselected@example.test","password":PASSWORD,
               "data":{"username":"unselected"}}),
    )
    .await;
    assert_eq!(added.status(), 200);
    let added = body(added).await;
    let user = added["user"]["id"].as_str().unwrap();
    let owner_session = get(&app, &owner, "/get-session").await;
    let owner_sid = owner_session["session"]["id"].as_str().unwrap();
    Organization::configured(OrganizationOptions {
        teams: true,
        ..Default::default()
    })
    .add_member_with(
        selected(),
        &db,
        owner_sid,
        json!({"userId":user,"role":"member"}),
    )
    .await
    .unwrap();
    let login = post(
        &app,
        "",
        LOGIN,
        json!({"username":"unselected","password":PASSWORD}),
    )
    .await;
    assert_eq!(login.status(), 200);
    let jar = login.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let selected_session = get(&app, jar, "/get-session").await;
    let sid = selected_session["session"]["id"].as_str().unwrap();
    let mut headers = HeaderMap::new();
    headers.insert(COOKIE, HeaderValue::from_str(jar).unwrap());
    let mut profile = auth_core::Registry::default();
    for plugin in [username(), admin(), organization(true), two_factor()] {
        profile.register(plugin).unwrap();
    }
    let connection = db.auth_connection();
    let read = || users::unselected::read(selected(), &connection, &profile, &headers);
    assert!(read().await.unwrap().is_none());

    // Only the disposable fixture makes a row representable for this read test.
    db.execute_batch("DROP TRIGGER policy_session_UPDATE; DROP TRIGGER session_scope;")
        .await
        .unwrap();
    db.execute(
        "UPDATE session SET activeOrganizationId=NULL WHERE id=?",
        [sid],
    )
    .await
    .unwrap();
    let projected = read().await.unwrap().unwrap();
    assert_eq!(projected["session"]["id"], sid);
    assert_eq!(projected["user"]["id"], user);
    assert_eq!(
        projected["session"].get("activeOrganizationId"),
        Some(&Value::Null)
    );
    assert_eq!(projected["session"].get("activeTeamId"), Some(&Value::Null));
    assert!(projected["session"].get("token").is_none());
    assert!(get(&app, jar, "/get-session").await.is_null());
    assert_eq!(
        request(&app, Method::GET, "/organization/list-members", jar, None)
            .await
            .status(),
        401
    );

    db.execute("UPDATE user SET twoFactorEnabled=1 WHERE id=?", [user])
        .await
        .unwrap();
    assert!(read().await.unwrap().is_none());
    db.execute(
        "INSERT INTO factor_session(sessionId,userId) VALUES(?,?)",
        params![sid, user],
    )
    .await
    .unwrap();
    assert!(read().await.unwrap().is_some());

    db.execute("DELETE FROM member WHERE userId=?", [user])
        .await
        .unwrap();
    let row = db
        .query("SELECT id FROM session WHERE id=?", [sid])
        .await
        .unwrap()
        .next()
        .await
        .unwrap();
    assert!(row.is_some());
    assert!(read().await.unwrap().is_none());
}

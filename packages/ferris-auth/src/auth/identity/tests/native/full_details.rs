use super::*;
use crate::plugins::organization::Organization;

#[path = "full_details/checks.rs"]
mod checks;

const FULL: &str = "/organization/get-full-organization";
const SESSION: &str = "/get-session";

async fn create(app: &Router, owner: &str, slug: &str, email: &str) -> Value {
    let made = post(
        app,
        owner,
        "/organization/create",
        json!({"name":slug,"slug":slug}),
    )
    .await;
    assert_eq!(made.status(), 200);
    let invitation = post(
        app,
        owner,
        "/organization/invite-member",
        json!({"email":email,"role":"member"}),
    )
    .await;
    assert_eq!(invitation.status(), 200);
    body(made).await
}

#[tokio::test]
async fn full_details_checks_target_membership_and_target_role() {
    let options = OrganizationOptions {
        teams: true,
        allow_user_to_create_organization: true,
        ..Default::default()
    };
    let (_dir, app, db, owner) = configured(options).await;
    let supplied = json!({"name":"Reader","email":"reader@example.test","password":PASSWORD,
        "data":{"username":"reader"}});
    let reader = post(&app, &owner, "/admin/create-user", supplied).await;
    assert_eq!(reader.status(), 200);
    let reader = body(reader).await["user"]["id"].clone();
    let service = Organization::configured(options);
    let a = create(&app, &owner, "first", "first-invite@example.test").await;
    let owner_session = get(&app, &owner, SESSION).await;
    let sid = owner_session["session"]["id"].as_str().unwrap();
    service
        .add_member_with(
            selected(),
            &db,
            sid,
            json!({"userId":reader,"role":"admin"}),
        )
        .await
        .unwrap();
    let b = create(&app, &owner, "second", "second-invite@example.test").await;
    service
        .add_member_with(
            selected(),
            &db,
            sid,
            json!({"userId":reader,"role":"member"}),
        )
        .await
        .unwrap();

    let login = post(
        &app,
        "",
        LOGIN,
        json!({"username":"reader","password":PASSWORD}),
    )
    .await;
    assert_eq!(login.status(), 200);
    let jar = login.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let select = post(
        &app,
        jar,
        "/organization/set-active",
        json!({"organizationId":b["id"]}),
    )
    .await;
    assert_eq!(select.status(), 200);
    let a_id = a["id"].as_str().unwrap();
    let b_id = b["id"].as_str().unwrap();
    let before = get(&app, jar, FULL).await;
    assert_eq!(before["id"], b_id);
    assert_eq!(before["invitations"], json!([]));
    let target = format!("{FULL}?organizationId={a_id}");
    checks::projection(&app, jar, &target, a_id, b_id).await;
    let session = get(&app, jar, SESSION).await;
    let sid = session["session"]["id"].as_str().unwrap();
    let legacy = service
        .call_with(selected(), &db, sid, FULL, json!({"organizationId":a_id}))
        .await;
    assert_eq!(legacy.unwrap_err().status, 403);

    db.execute(
        "DELETE FROM member WHERE organizationId=? AND userId=?",
        libsql::params![a_id, reader.as_str().unwrap()],
    )
    .await
    .unwrap();
    let revoked = request(&app, Method::GET, &target, jar, None).await;
    assert_eq!(revoked.status(), 403);
    assert_eq!(
        body(revoked).await["code"],
        "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION"
    );
    assert_eq!(
        get(&app, jar, SESSION).await["session"]["activeOrganizationId"],
        b_id
    );
    assert_eq!(get(&app, jar, FULL).await["invitations"], json!([]));
}

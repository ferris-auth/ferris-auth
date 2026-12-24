use super::*;
use crate::plugins::organization::Organization;

#[tokio::test]
async fn deleting_last_seat_revokes_the_nullable_caller() {
    let (_dir, app, db, owner) = fixtures::install_fixture(options(), true).await;
    let target = created(&app, &owner, "last-seat").await;
    let added = post(
        &app,
        &owner,
        "/admin/create-user",
        json!({"name":"Single seat owner","email":"one-seat@example.test","password":PASSWORD,
               "data":{"username":"single_seat"}}),
    )
    .await;
    assert_eq!(added.status(), 200);
    let added = body(added).await;
    let owner_session = get(&app, &owner, SESSION).await;
    Organization::configured(options())
        .add_member_with(
            selected(),
            &db,
            owner_session["session"]["id"].as_str().unwrap(),
            json!({"userId":added["user"]["id"],"role":"owner"}),
        )
        .await
        .unwrap();
    let single = sign_in(&app, "single_seat").await;
    let listed = get(&app, &single, "/organization/list").await;
    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(listed[0]["id"], target);
    let removed = post(&app, &single, DELETE, json!({"organizationId":target})).await;
    assert_eq!(removed.status(), 200);
    assert!(get(&app, &single, SESSION).await.is_null());
    assert_eq!(
        request(&app, Method::GET, "/organization/list", &single, None)
            .await
            .status(),
        401
    );
}

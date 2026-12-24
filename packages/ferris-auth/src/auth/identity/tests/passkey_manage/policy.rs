use super::*;

const LIST: &str = "/passkey/list-user-passkeys";
const EDIT: &str = "/passkey/update-passkey";
const DELETE: &str = "/passkey/delete-passkey";

#[tokio::test]
async fn foreign_and_absent_are_indistinguishable() {
    let (_dir, app, db, cookie) = native::setup().await;
    super::super::passkeys::register(&app, &cookie).await;
    let original = get(&app, &cookie, LIST).await;
    let owned = original[0]["id"].as_str().unwrap();
    use crate::{
        adapters::selected,
        plugins::{OrganizationOptions, organization::Organization},
    };
    let me = get(&app, &cookie, "/get-session").await;
    let sid = me["session"]["id"].as_str().unwrap();
    let person = json!({"name":"Reader","email":"reader@example.test","password":PASSWORD,
                     "data":{"username":"reader"}});
    let data = body(post(&app, &cookie, "/admin/create-user", person).await).await;
    let member = json!({"userId":data["user"]["id"],"role":"member"});
    Organization::configured(OrganizationOptions {
        teams: true,
        ..Default::default()
    })
    .add_member_with(selected(), &db, sid, member)
    .await
    .unwrap();
    let r = post(
        &app,
        "",
        LOGIN,
        json!({"username":"reader","password":PASSWORD}),
    )
    .await;
    assert_eq!(r.status(), 200);
    let other = r.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    assert_eq!(get(&app, other, LIST).await, json!([]));
    for path in [EDIT, DELETE] {
        for key in [owned.to_string(), id()] {
            let data = json!({"id":key,"name":"foreign"});
            let r = post(&app, other, path, data).await;
            assert_eq!(r.status(), 404);
            assert_eq!(
                body(r).await,
                json!({"code":"PASSKEY_NOT_FOUND","message":"Passkey not found"})
            );
        }
    }
    assert_eq!(get(&app, &cookie, LIST).await, original);
}

#[tokio::test]
async fn bounded_names_and_legacy_metadata() {
    let (_dir, app, db, cookie) = native::setup().await;
    super::super::passkeys::register(&app, &cookie).await;
    let original = get(&app, &cookie, LIST).await;
    let key = &original[0]["id"];
    for name in ["a".repeat(257), "é".repeat(129)] {
        let r = post(&app, &cookie, EDIT, json!({"id":key,"name":name})).await;
        assert_eq!(r.status(), 400);
    }
    assert_eq!(get(&app, &cookie, LIST).await, original);
    db.execute("UPDATE passkey SET credentialID='unmatched'", ())
        .await
        .unwrap();
    let unmatched = get(&app, &cookie, LIST).await;
    assert!(unmatched[0].get("publicKey").is_none());
    db.execute(
        "UPDATE passkey SET credentialID=?",
        [original[0]["credentialID"].as_str().unwrap()],
    )
    .await
    .unwrap();
    db.execute("UPDATE passkey SET publicKey='legacy fixture'", ())
        .await
        .unwrap();
    let keys = get(&app, &cookie, LIST).await;
    assert!(keys[0].get("publicKey").is_none());
    let label = "é".repeat(128);
    let r = post(&app, &cookie, EDIT, json!({"id":key,"name":label})).await;
    assert_eq!(r.status(), 200);
    let item = body(r).await;
    assert_eq!(item["passkey"]["name"], label);
    assert!(item["passkey"].get("publicKey").is_none());
    assert_eq!(
        post(&app, &cookie, DELETE, json!({"id":key}))
            .await
            .status(),
        200
    );
}

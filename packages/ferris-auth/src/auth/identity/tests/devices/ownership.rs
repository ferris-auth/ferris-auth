use super::*;
use crate::{
    adapters::selected,
    plugins::{OrganizationOptions, organization::Organization},
};

#[tokio::test]
async fn only_active_sessions_of_the_caller_can_be_managed() {
    let (_dir, app, db, c) = native::setup().await;
    let me = get(&app, &c, GET).await;
    let sid = me["session"]["id"].as_str().unwrap();
    let person = json!({"name":"Reader","email":"reader@example.test","password":PASSWORD,
                     "data":{"username":"reader"}});
    let data = body(post(&app, &c, "/admin/create-user", person).await).await;
    let member = json!({"userId":data["user"]["id"],"role":"member"});
    Organization::configured(OrganizationOptions {
        teams: true,
        ..Default::default()
    })
    .add_member_with(selected(), &db, sid, member)
    .await
    .unwrap();
    let other = login(&app, "reader").await;
    let foreign = get(&app, &other, LIST).await;
    assert_eq!(foreign.as_array().unwrap().len(), 1);
    for token in [
        foreign[0]["token"].clone(),
        json!(other.split_once('=').unwrap().1),
    ] {
        let r = post(&app, &c, ONE, json!({"token":token})).await;
        assert_eq!(body(r).await, json!({"status":true}));
        assert_eq!(get(&app, &other, LIST).await, foreign);
    }
    let expired = login(&app, "fixture").await;
    let session = get(&app, &expired, GET).await;
    let id = session["session"]["id"].as_str().unwrap();
    db.execute("UPDATE session SET expiresAt=createdAt WHERE id=?", [id])
        .await
        .unwrap();
    let list = get(&app, &c, LIST).await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    let r = post(&app, &c, ONE, json!({"token":list[0]["token"]})).await;
    assert!(r.headers().contains_key("set-cookie"));
    assert!(get(&app, &c, GET).await.is_null());
    assert_eq!(get(&app, &other, LIST).await, foreign);
}

#[tokio::test]
async fn retained_session_reports_failure_without_clearing_cookie() {
    let (_dir, app, db, c) = setup().await;
    let list = get(&app, &c, LIST).await;
    db.execute_batch(
        "CREATE TRIGGER skip_delete BEFORE DELETE ON session BEGIN SELECT RAISE(IGNORE); END;",
    )
    .await
    .unwrap();
    let r = post(&app, &c, ONE, json!({"token":list[0]["token"]})).await;
    assert!(!r.headers().contains_key("set-cookie"));
    assert_eq!(body(r).await, json!({"status":false}));
    assert_eq!(get(&app, &c, LIST).await, list);
}

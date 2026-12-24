use super::*;
use crate::plugins::OrganizationOptions;

async fn value(db: &Connection) -> String {
    db.query("SELECT lastLoginMethod FROM user", ())
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap()
        .get(0)
        .unwrap()
}

#[tokio::test]
async fn completed_recovery_updates_primary_hint_and_opted_in_method() {
    let options = OrganizationOptions {
        teams: true,
        ..Default::default()
    };
    let (_dir, app, db, cookie) = native::configured_storage(options, true).await;
    let codes = enable(&app, &cookie).await;
    let app = app.layer(Extension(super::options(false)));
    db.execute("UPDATE user SET lastLoginMethod='passkey'", ())
        .await
        .unwrap();
    let p = pending(&app, &cookie, false).await;
    assert_eq!(value(&db).await, "passkey");

    let denied = post(&app, &p, BACKUP, json!({"code":"invalid"})).await;
    assert!(!hint(&denied));
    assert!(!hint(
        &post(
            &app,
            &p,
            BACKUP,
            json!({"code":codes[0],"disableSession":true})
        )
        .await
    ));
    assert_eq!(value(&db).await, "passkey");

    let p = pending(&app, "", false).await;
    db.execute(
        "UPDATE user SET banned=1,banExpires=1,banReason='expired fixture'",
        (),
    )
    .await
    .unwrap();
    let complete = || post(&app, &p, BACKUP, json!({"code":codes[1]}));
    let accepted = complete().await;
    assert_eq!(accepted.status(), 200);
    assert!(
        find(
            &accepted,
            "__Host-better-auth.last_used_login_method=username;"
        )
        .is_some()
    );
    assert!(find(&accepted, SESSION).is_some());
    assert_eq!(value(&db).await, "username");
    let user = body(accepted).await["user"].clone();
    assert_eq!(user["banned"], false);
    assert!(user["banReason"].is_null() && user["banExpires"].is_null());
    let replay = complete().await;
    assert_eq!(replay.status(), 401);
    assert!(!hint(&replay));
}

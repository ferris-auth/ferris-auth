use super::*;

pub(super) async fn mfa_and_revocation(
    db: &Connection,
    connection: &crate::storage::Connection,
    profile: &auth_core::Registry,
    headers: &HeaderMap,
    sid: &str,
    user: &str,
) {
    let read = || users::unselected::read(selected(), connection, profile, headers);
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

pub(super) async fn transitions(app: &Router, jar: &str, org: &str) {
    let clear = post(
        app,
        jar,
        "/organization/set-active",
        json!({"organizationId":null}),
    )
    .await;
    assert_eq!(clear.status(), 200);
    assert!(
        clear.headers()[SET_COOKIE]
            .to_str()
            .unwrap()
            .starts_with(jar)
    );
    assert!(body(clear).await.is_null());
    let listed = get(app, jar, "/organization/list").await;
    assert_eq!(listed[0]["id"], org);
    let inactive = post(app, jar, "/organization/set-active", json!({})).await;
    assert_eq!(inactive.status(), 200);
    assert!(!inactive.headers().contains_key(SET_COOKIE));
    assert!(body(inactive).await.is_null());
    let foreign = post(
        app,
        jar,
        "/organization/set-active",
        json!({"organizationId":"foreign"}),
    )
    .await;
    assert_eq!(foreign.status(), 403);
    let select = post(
        app,
        jar,
        "/organization/set-active",
        json!({"organizationId":org}),
    )
    .await;
    assert_eq!(select.status(), 200);
    assert_eq!(body(select).await["id"], org);
    assert_eq!(
        get(app, jar, "/get-session").await["session"]["activeOrganizationId"],
        org
    );
    let denied = post(
        app,
        jar,
        "/organization/set-active",
        json!({"organizationId":"foreign"}),
    )
    .await;
    assert_eq!(denied.status(), 403);
    assert!(!denied.headers().contains_key(SET_COOKIE));
    assert!(get(app, jar, "/get-session").await["session"]["activeOrganizationId"].is_null());
    let clear = post(
        app,
        jar,
        "/organization/set-active",
        json!({"organizationId":null}),
    )
    .await;
    assert_eq!(clear.status(), 200);
    assert!(!clear.headers().contains_key(SET_COOKIE));
}

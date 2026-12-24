use super::*;
use axum::Extension;

#[tokio::test]
async fn configured_ban_reason_applies_only_to_missing_or_empty_reason() {
    let f = Fixture::init(true).await;
    let configured = f
        .app
        .clone()
        .layer(Extension(AdminDefaultBanReason("Synthetic policy".into())));
    let empty = f
        .app
        .clone()
        .layer(Extension(AdminDefaultBanReason(String::new())));
    let id =
        f.db.query("SELECT id FROM user WHERE username='alice'", ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap()
            .get::<String>(0)
            .unwrap();
    for (app, supplied, expected) in [
        (&f.app, None, "No reason"),
        (&empty, None, "No reason"),
        (&configured, None, "Synthetic policy"),
        (&configured, Some(""), "Synthetic policy"),
        (&configured, Some("Explicit reason"), "Explicit reason"),
    ] {
        let mut data = json!({"userId":id});
        if let Some(reason) = supplied {
            data["banReason"] = json!(reason);
        }
        let reply = request(app, Method::POST, "/admin/ban-user", &f.cookie, Some(data)).await;
        assert_eq!(reply.status(), 200);
        assert!(!reply.headers().contains_key("set-cookie"));
        let out = body(reply).await;
        assert_eq!(out["user"]["banned"], true);
        assert_eq!(out["user"]["banReason"], expected);
        assert!(out["user"]["banExpires"].is_null());
        let row =
            f.db.query("SELECT banReason FROM user WHERE id=?", [id.as_str()])
                .await
                .unwrap()
                .next()
                .await
                .unwrap()
                .unwrap();
        assert_eq!(row.get::<String>(0).unwrap(), expected);
    }
    let unban = request(
        &configured,
        Method::POST,
        "/admin/unban-user",
        &f.cookie,
        Some(json!({"userId":id})),
    )
    .await;
    assert_eq!(unban.status(), 200);
    assert!(body(unban).await["user"]["banReason"].is_null());
    let row =
        f.db.query("SELECT banReason FROM user WHERE id=?", [id.as_str()])
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap();
    assert_eq!(row.get::<Option<String>>(0).unwrap(), None);
}

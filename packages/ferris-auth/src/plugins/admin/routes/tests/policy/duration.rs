use super::*;
use axum::Extension;

#[tokio::test]
async fn configured_ban_duration_uses_default_for_omission_and_zero() {
    let f = Fixture::init(true).await;
    let configured = f.app.clone().layer(Extension(AdminDefaultBanDuration(120)));
    let uid =
        f.db.query("SELECT id FROM user WHERE username='alice'", ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap()
            .get::<String>(0)
            .unwrap();
    for (router, input, expected) in [
        (&f.app, None, None),
        (&configured, None, Some(120)),
        (&configured, Some(0), Some(120)),
        (&configured, Some(30), Some(30)),
    ] {
        let mut data = json!({"userId":uid});
        if let Some(seconds) = input {
            data["banExpiresIn"] = json!(seconds);
        }
        let before = auth::now_millis();
        let reply = request(
            router,
            Method::POST,
            "/admin/ban-user",
            &f.cookie,
            Some(data),
        )
        .await;
        let after = auth::now_millis();
        assert_eq!(reply.status(), 200);
        assert!(!reply.headers().contains_key("set-cookie"));
        let result = body(reply).await;
        assert_eq!(result["user"]["banned"], true);
        let stored =
            f.db.query("SELECT banExpires FROM user WHERE id=?1", [uid.as_str()])
                .await
                .unwrap()
                .next()
                .await
                .unwrap()
                .unwrap()
                .get::<Option<i64>>(0)
                .unwrap();
        if let Some(seconds) = expected {
            let projected = chrono::DateTime::parse_from_rfc3339(
                result["user"]["banExpires"].as_str().unwrap(),
            )
            .unwrap()
            .timestamp_millis();
            assert_eq!(stored, Some(projected));
            assert!((before + seconds * 1000..=after + seconds * 1000).contains(&projected));
        } else {
            assert!(result["user"]["banExpires"].is_null());
            assert_eq!(stored, None);
        }
    }
}

use super::*;
use better_auth::{Builder, adapters::SeaOrmAdapter, plugins::*};
use std::sync::Arc;

#[tokio::test]
async fn activation_requires_the_configured_plugin_in_order() {
    assert!(Builder::default().plugin(mcp()).is_err());
    assert!(Builder::default().plugin(oauth_provider()).is_err());
    let duplicate = Builder::default()
        .plugin(jwt())
        .unwrap()
        .plugin(mcp())
        .unwrap();
    assert!(duplicate.plugin(oauth_provider()).is_err());
    for mode in 0..3 {
        let dir = tempfile::tempdir().unwrap();
        let db = Arc::new(
            libsql::Builder::new_local(dir.path().join("test"))
                .build()
                .await
                .unwrap(),
        );
        let base = || {
            Builder::default()
                .adapter(SeaOrmAdapter)
                .plugin(username())
                .unwrap()
                .plugin(admin())
                .unwrap()
                .plugin(organization(true))
                .unwrap()
                .plugin(two_factor())
                .unwrap()
        };
        let key = better_auth::provider::Service::new(
            &origin(),
            &uuid::Uuid::now_v7().to_string(),
            &[9; 32],
        )
        .unwrap();
        assert!(
            base()
                .plugin(jwt())
                .unwrap()
                .build(db.clone(), config())
                .await
                .is_err()
        );
        let mut b = base();
        if mode == 1 {
            b = b.plugin(jwt()).unwrap().provider(key.clone()).unwrap()
        }
        if mode == 2 {
            b = b
                .plugin(jwt())
                .unwrap()
                .plugin(oauth_provider())
                .unwrap()
                .provider(
                    key.client(
                        CLIENT,
                        REDIRECT,
                        "https://resource.example.test/list",
                        "items:read",
                        |a| a.home,
                    )
                    .unwrap(),
                )
                .unwrap();
        }
        let app = b.build(db.clone(), config()).await.unwrap();
        for (name, on) in [("jwks", mode > 0), ("oauthClient", mode == 2)] {
            let rows = db.connect().unwrap();
            let mut r = rows
                .query("SELECT name FROM sqlite_schema WHERE name=?", [name])
                .await
                .unwrap();
            assert_eq!(r.next().await.unwrap().is_some(), on);
        }
        let path = "/.well-known/oauth-authorization-server";
        let r = send(&app, path, "", "", None).await;
        assert_eq!(r.0 == 200, mode == 2);
        assert_eq!(send(&app, "/mcp", "", "", Some("{}".into())).await.0, 404);
        assert!(
            send(&app, "/api/auth/oauth2/register", "", "", Some("{}".into()))
                .await
                .0
                >= 400
        );
        assert!(send(&app, "/api/auth/jwks", "", "", None).await.0 >= 400);
    }
}

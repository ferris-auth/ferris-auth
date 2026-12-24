use ferris_auth::{Builder, Config, plugins::*};
use std::sync::Arc;

#[tokio::test]
async fn managed_never_installs_on_an_empty_store() {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(
        libsql::Builder::new_local(dir.path().join("empty.db"))
            .build()
            .await
            .unwrap(),
    );
    let b = Builder::default()
        .plugin(username())
        .unwrap()
        .plugin(admin())
        .unwrap()
        .plugin(organization(true))
        .unwrap();
    #[cfg(feature = "sea-orm")]
    let b = b.adapter(ferris_auth::adapters::SeaOrmAdapter);
    let config = Config {
        origin: "https://console.example.test".into(),
        factor_keyring: None,
        turnstile: None,
    };
    assert!(
        b.managed_routes(
            db.clone(),
            config,
            "test",
            |user, session, _| serde_json::json!({ "user":user,"session":session })
        )
        .await
        .is_err()
    );
    assert!(
        db.connect()
            .unwrap()
            .query("SELECT name FROM sqlite_master", ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .is_none()
    );
}

#[path = "managed/projection.rs"]
mod projection;

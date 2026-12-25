use axum::Router;
use ferris_auth::{
    ApiKeyRequestSessions, Builder, Config, adapters::Adapter, bootstrap_with, plugins::*,
};
use serde_json::{Value, json};
use std::sync::Arc;
#[path = "fixture/http.rs"]
mod http;
pub use http::get;
use http::{body, send};

pub(super) const ORIGIN: &str = "https://example.test";
const PASSWORD: &str = "request-context-fixture-password";
pub const COOKIE: &str = "__Host-better-auth.session_token";

pub struct Fixture {
    _directory: tempfile::TempDir,
    pub db: Arc<libsql::Database>,
    pub enabled: Router,
    pub org: uuid::Uuid,
    pub cookie: String,
    pub key: Value,
}

pub fn profile(adapter: Adapter) -> Builder {
    Builder::default()
        .adapter(adapter)
        .plugin(username())
        .unwrap()
        .plugin(admin())
        .unwrap()
        .plugin(organization(false))
        .unwrap()
        .plugin(api_key(vec![KeyConfig::User]))
        .unwrap()
}

pub fn config() -> Config {
    Config {
        origin: ORIGIN.into(),
        factor_keyring: None,
        turnstile: None,
    }
}

impl Fixture {
    pub async fn new(adapter: Adapter) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let db = Arc::new(
            libsql::Builder::new_local(directory.path().join("auth"))
                .build()
                .await
                .unwrap(),
        );
        let browser = profile(adapter).build(db.clone(), config()).await.unwrap();
        bootstrap_with(adapter, &db, "fixture", "fixture@example.test", PASSWORD)
            .await
            .unwrap();
        let db_conn = db.connect().unwrap();
        let mut rows = db_conn
            .query("SELECT id FROM organization", ())
            .await
            .unwrap();
        let org: String = rows.next().await.unwrap().unwrap().get(0).unwrap();
        let org = org.parse().unwrap();
        drop(rows); // The next request writes through a different connection.
        let login = send(
            &browser,
            "POST",
            "sign-in/username",
            &[],
            json!({"username":"fixture","password":PASSWORD}),
        )
        .await;
        assert_eq!(login.status(), 200);
        let cookie = login
            .headers()
            .get("set-cookie")
            .unwrap()
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned();
        let issued = send(
            &browser,
            "POST",
            "api-key/create",
            &[("cookie", &cookie)],
            json!({"configId":"user","name":"Request context fixture"}),
        )
        .await;
        assert_eq!(issued.status(), 200);
        let key = body(issued).await;
        assert!(key["key"].as_str().is_some());
        let options = ApiKeyRequestSessions {
            organization_id: org,
            allow_organization_list: true,
        };
        let enabled = profile(adapter)
            .api_key_request_sessions(options)
            .build(db.clone(), config())
            .await
            .unwrap();
        Self {
            _directory: directory,
            db,
            enabled,
            org,
            cookie,
            key,
        }
    }

    pub async fn number(&self, sql: &str) -> i64 {
        self.db
            .connect()
            .unwrap()
            .query(sql, ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap()
            .get(0)
            .unwrap()
    }

    pub async fn exec(&self, sql: &str) {
        self.db.connect().unwrap().execute(sql, ()).await.unwrap();
    }
}

use super::*;
use crate::{Builder, Config, adapters::selected, plugins::*};

fn full() -> Builder {
    profile(OrganizationOptions {
        teams: true,
        ..Default::default()
    }, false)
}
fn profile(options: OrganizationOptions, store: bool) -> Builder {
    [
        username(),
        admin(),
        organization_with(options),
        two_factor_with_issuer("Fixture Lab"),
        passkey(),
        api_key(vec![KeyConfig::User, KeyConfig::Organization]),
        last_login_method_with(LastLoginOptions { store_in_database: store, ..Default::default() }),
    ]
    .into_iter()
    .fold(Builder::default().adapter(selected()), |b, p| {
        b.plugin(p).unwrap()
    })
}

fn config() -> Config {
    let keys = json!({"active":"test","keys":[{"id":"test","key":URL_SAFE_NO_PAD.encode([1;32])}]});
    Config {
        origin: ORIGIN.into(),
        factor_keyring: Some(keys.to_string().into()),
        turnstile: None,
    }
}

pub(super) async fn setup() -> (tempfile::TempDir, Router, Connection, String) {
    configured(OrganizationOptions {
        teams: true,
        ..Default::default()
    })
    .await
}
pub(super) async fn configured(
    options: OrganizationOptions,
) -> (tempfile::TempDir, Router, Connection, String) {
    configured_storage(options, false).await
}

pub(super) async fn configured_storage(
    options: OrganizationOptions, store: bool,
) -> (tempfile::TempDir, Router, Connection, String) {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(
        libsql::Builder::new_local(dir.path().join("test.db"))
            .build()
            .await
            .unwrap(),
    );
    let _router = profile(options, store)
        .build_native_sqlite(db.clone(), config())
        .await
        .unwrap();
    insert_admin(
        selected(),
        &db,
        "fixture".into(),
        "test@example.test".into(),
        hash_password(PASSWORD).unwrap(),
    )
    .await
    .unwrap();
    let conn = db.connect().unwrap();
    assert!(full().build(db.clone(), config()).await.is_err());
    let different = OrganizationOptions { active_teams: !options.active_teams, ..options };
    assert!(profile(different, store).build_native_sqlite(db.clone(), config()).await.is_err());
    let app = profile(options, store)
        .build_native_sqlite(db.clone(), config())
        .await
        .unwrap();
    let app = Router::new()
        .fallback_service(app)
        .layer(axum::middleware::map_request(
            |mut request: axum::extract::Request| async move {
                *request.uri_mut() = format!("/api/auth{}", request.uri()).parse().unwrap();
                request
            },
        ));
    let r = post(&app, "", LOGIN, json!({"username":"FIXTURE","password":PASSWORD})).await;
    assert_eq!(r.status(), 200);
    let cookie = r.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    (dir, app, conn, cookie)
}

#[tokio::test]
async fn explicit_native_profile_does_not_convert_existing_installations() {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(
        libsql::Builder::new_local(dir.path().join("existing.db"))
            .build()
            .await
            .unwrap(),
    );
    let conn = db.connect().unwrap();
    let _app = full().build(db.clone(), config()).await.unwrap();
    assert!(full().build_native_sqlite(db.clone(), config()).await.is_err());
    let _again = full().build(db, config()).await.unwrap();
    assert!(
        conn.query("SELECT 1 FROM sqlite_schema WHERE name='policy_user_INSERT'", ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .is_none()
    );
}

#[path = "native/last_login.rs"]
mod last_login;

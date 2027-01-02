use super::*;
use crate::{Builder, Config, HostIdentity, adapters::selected, plugins::*};
const GENERATE: &str = "/two-factor/generate-backup-codes";
const DISABLE: &str = "/two-factor/disable";

#[tokio::test]
async fn server_calls_and_optional_routes_share_the_managed_session() {
    let (dir, _, db, c) = setup().await;
    let database = Arc::new(
        libsql::Builder::new_local(dir.path().join("test.db"))
            .build()
            .await
            .unwrap(),
    );
    let profile = [
        username(),
        admin(),
        organization(false),
        two_factor(),
        passkey(),
    ]
    .into_iter()
    .fold(Builder::default().adapter(selected()), |b, p| {
        b.plugin(p).unwrap()
    });
    let config = Config {
        origin: ORIGIN.into(),
        turnstile: None,
        factor_keyring: Some(
            json!({"active":"test","keys":[{"id":"test","key":URL_SAFE_NO_PAD.encode([1;32])}]})
                .to_string()
                .into(),
        ),
    };
    let policy = HostIdentity {
        normalize_username: None,
        legacy_passkey_routes: true,
        honor_sign_in_options: false,
        project_session: |user, session, _| json!({"user":user,"session":session}),
    };
    let (app, api) = profile
        .managed_with_api(database, config, "fixture", policy)
        .await
        .unwrap();
    let mut h = HeaderMap::new();
    h.insert("cookie", HeaderValue::from_str(&c).unwrap());
    let password = json!({"password":PASSWORD});
    for path in [GENERATE, DISABLE, ALL, "/verify-password"] {
        assert_eq!(post(&app, &c, path, password.clone()).await.status(), 404);
    }
    assert!(api.verify_password(&h, "wrong".into()).await.is_err());
    api.verify_password(&h, PASSWORD.into()).await.unwrap();
    assert!(api.verify_totp(&h, "123456").await.is_err());
    let app = app
        .merge(api.session_routes())
        .merge(api.recovery_routes().unwrap());
    assert_eq!(get(&app, &c, LIST).await.as_array().unwrap().len(), 1);
    let setup = body(post(&app, &c, "/two-factor/setup", password.clone()).await).await;
    let secret = totp_rs::Secret::try_from_base32(setup["secret"].as_str().unwrap()).unwrap();
    let code = generate_totp(secret.as_bytes()).unwrap();
    let r = post(&app, &c, "/two-factor/confirm", json!({"code":code})).await;
    assert_eq!(r.status(), 204);
    assert!(api.verify_totp(&h, &code).await.is_err());
    db.execute("UPDATE factor_state SET lastStep=0", ())
        .await
        .unwrap();
    api.verify_totp(&h, &code).await.unwrap();
    assert!(api.verify_totp(&h, &code).await.is_err());
    let wrong = json!({"password":"wrong"});
    assert_eq!(post(&app, &c, GENERATE, wrong.clone()).await.status(), 400);
    assert_eq!(post(&app, &c, DISABLE, wrong).await.status(), 400);
    let codes = body(post(&app, &c, GENERATE, password.clone()).await).await;
    assert_eq!(codes["status"], true);
    assert_ne!(codes["backupCodes"], setup["backupCodes"]);
    assert!(
        api.verify_totp(&h, codes["backupCodes"][0].as_str().unwrap())
            .await
            .is_err()
    );
    assert_eq!(post(&app, &c, DISABLE, password).await.status(), 200);
    assert!(api.verify_password(&h, PASSWORD.into()).await.is_err());
}

use super::*;
use crate::{Builder, Config, adapters::selected, plugins::*};

fn full() -> Builder {
    profile(OrganizationOptions {
        teams: true,
        ..Default::default()
    })
}
fn profile(options: OrganizationOptions) -> Builder {
    [
        username(),
        admin(),
        organization_with(options),
        two_factor_with_issuer("Fixture Lab"),
        passkey(),
        api_key(vec![KeyConfig::User, KeyConfig::Organization]),
        last_login_method(),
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

#[path = "native/setup.rs"]
mod fixtures;
pub(super) use fixtures::{configured, setup};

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

#[path = "native/full_details.rs"]
mod full_details;

#[path = "native/unselected.rs"]
mod unselected;

#[path = "native/key_provenance.rs"]
mod key_provenance;

#[path = "native/delete_selection.rs"]
mod delete_selection;

#[path = "native/team_hint.rs"]
mod team_hint;

#[path = "native/expired_ban.rs"]
mod expired_ban;

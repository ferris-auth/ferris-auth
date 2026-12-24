use super::*;
use crate::{adapters::selected, plugins::*};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

async fn recorded(db: &Connection) -> Option<String> {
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
async fn pending_recovery_writes_hints_only_after_session_issue() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let hints = LastLoginOptions {
        store_in_database: true,
        custom_resolve_method: |path| (path == BACKUP).then_some("username"),
        before_store_cookie_async: Some(|path, method| {
            Box::pin(async move {
                tokio::task::yield_now().await;
                assert_eq!(method, "username");
                let index = CALLS.fetch_add(1, SeqCst);
                assert_eq!(path, if index == 0 { LOGIN } else { BACKUP });
                index == 1
            })
        }),
        ..Default::default()
    };
    let dir = tempfile::tempdir().unwrap();
    let db = libsql::Builder::new_local(dir.path().join("hints.db"))
        .build()
        .await
        .unwrap();
    let mut p = auth_core::Registry::default();
    for item in [
        username(),
        admin(),
        organization(false),
        two_factor(),
        last_login_method_with(hints),
    ] {
        p.register(item).unwrap();
    }
    crate::auth::schema::install(&db, &p, selected())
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
    let config =
        json!({"active":"test","keys":[{"id":"test","key":URL_SAFE_NO_PAD.encode([1;32])}]});
    let keys = Keyring::from_json(&config.to_string()).unwrap();
    let settings = Settings {
        enabled: Some(settings::Enabled::new(ORIGIN, Some(keys)).unwrap()),
        captcha: None,
    };
    let app = build(
        crate::storage::local(db.into()),
        HeaderValue::from_static(ORIGIN),
        settings,
        p,
        false,
        selected(),
    )
    .layer(Extension(options(false)));
    let c = cookie(&login(&app, "").await);
    let codes = enable(&app, &c).await;
    assert_eq!(CALLS.load(SeqCst), 1);
    let clear = || conn.execute("UPDATE user SET lastLoginMethod=NULL", ());
    clear().await.unwrap();
    let p = pending(&app, &c, false).await;
    let wrong = post(&app, &p, BACKUP, json!({"code":"invalid"})).await;
    assert_eq!(wrong.status(), 401);
    assert!(!hint(&wrong));
    assert_eq!(CALLS.load(SeqCst), 1);
    assert_eq!(recorded(&conn).await, None);
    let skip = json!({"code":codes[0],"disableSession":true});
    let r = post(&app, &p, BACKUP, skip).await;
    assert_eq!(r.status(), 200);
    assert!(!hint(&r) && find(&r, SESSION).is_none());
    assert_eq!(recorded(&conn).await, None);
    assert_eq!(CALLS.load(SeqCst), 1);

    // Async approval governs the browser hint independently of DB storage.
    for i in 1..=2 {
        clear().await.unwrap();
        let p = pending(&app, "", false).await;
        assert_eq!(recorded(&conn).await, None);
        let r = post(&app, &p, BACKUP, json!({"code":codes[i]})).await;
        assert_eq!(r.status(), 200);
        assert!(find(&r, SESSION).is_some());
        assert_eq!(hint(&r), i == 1);
        if i == 1 {
            assert!(find(&r, "__Host-better-auth.last_used_login_method=username;").is_some());
        }
        assert_eq!(CALLS.load(SeqCst), i + 1);
        assert_eq!(recorded(&conn).await.as_deref(), Some("username"));
    }
}

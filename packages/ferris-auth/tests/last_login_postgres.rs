#![cfg(feature = "postgres")]

#[path = "last_login_postgres/fixture.rs"]
mod fixture;
use axum::body::to_bytes;
use ferris_auth::Postgres;
use fixture::*;
use serde_json::{Value, json};

#[tokio::test]
#[ignore = "requires two disposable socket-only databases and TEST_PG"]
async fn last_login_lifecycle() {
    let dir = std::env::var("TEST_PG").unwrap();
    assert!(
        dir.starts_with('/')
            && dir
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b))
    );
    for (name, store) in [("last_login_cookie", false), ("last_login_database", true)] {
        let db = Postgres::connect(
            &format!("postgres://postgres@localhost/{name}?host={dir}&sslmode=disable"),
            2,
        )
        .await
        .unwrap();
        let app = profile(store).build_postgres(&db, config()).await.unwrap();
        assert!(profile(!store).build_postgres(&db, config()).await.is_err());
        let count: i64 = read(&db, "SELECT count(*) FROM information_schema.columns WHERE table_schema='public' AND table_name='user' AND column_name='lastLoginMethod' AND data_type='text' AND is_nullable='YES'").await;
        assert_eq!(count, i64::from(store));
        db.bootstrap("fixture", "fixture@example.test", PASSWORD)
            .await
            .unwrap();

        let login = |password| {
            request(
                &app,
                "POST",
                "sign-in/username",
                "",
                json!({"username":"fixture","password":password}),
            )
        };
        let bad = login("invalid fixture password").await;
        assert_eq!(bad.status(), 401);
        assert_eq!(cookies(&bad).count(), 0);
        if store {
            assert_eq!(stored(&db).await, None);
        }

        let good = login(PASSWORD).await;
        assert_eq!(good.status(), 200);
        assert!(cookies(&good).any(
            |v| v == format!("{HINT}=username; Max-Age=2592000; Path=/; Secure; SameSite=Lax")
        ));
        let session = cookies(&good)
            .find(|v| v.starts_with("__Host-better-auth.session_token="))
            .unwrap()
            .split(';')
            .next()
            .unwrap();
        if store {
            assert_eq!(stored(&db).await.as_deref(), Some("username"));
        }

        let logout = request(&app, "POST", "sign-out", session, json!({})).await;
        assert_eq!(logout.status(), 200);
        assert!(!cookies(&logout).any(|v| v.starts_with(HINT)));
        let stale = request(&app, "GET", "get-session", session, Value::Null).await;
        assert_eq!(stale.status(), 200);
        assert_eq!(
            to_bytes(stale.into_body(), 4096).await.unwrap().as_ref(),
            b"null"
        );
        if store {
            assert_eq!(stored(&db).await.as_deref(), Some("username"));
        }
    }
}

use super::*;
use serde_json::Value;
#[path = "atomic.rs"]
mod atomic;

pub(super) async fn assert_no_replay(f: &Fixture, adapter: Adapter, raw: &str) {
    let disabled = profile(adapter)
        .build(f.db.clone(), config())
        .await
        .unwrap();
    for (app, headers) in [
        (&disabled, vec![("x-api-key", raw.into())]),
        (&f.enabled, vec![("authorization", format!("Bearer {raw}"))]),
        (&f.enabled, vec![("cookie", format!("{COOKIE}={raw}"))]),
    ] {
        let borrowed: Vec<_> = headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let observed = get(app, "get-session", &borrowed).await;
        assert_eq!(observed.0, 200);
        assert!(!observed.1);
        assert!(observed.2.is_null());
    }
    let query = get(&f.enabled, "get-session?key=ignored", &[]).await;
    assert_eq!(query.2, Value::Null);
    let backup = "__Host-better-auth.admin_session=fixture";
    for headers in [
        [("x-api-key", "short"), ("cookie", &f.cookie)],
        [("x-api-key", raw), ("cookie", &f.cookie)],
        [("x-api-key", raw), ("cookie", backup)],
        [("x-api-key", raw), ("authorization", "Bearer fixture")],
        [("x-api-key", raw), ("x-api-key", raw)],
    ] {
        for path in ["get-session", "organization/list"] {
            let denied = get(&f.enabled, path, &headers).await;
            assert_eq!(denied.0, 403);
            assert!(!denied.1);
            assert_eq!(denied.2["code"], "INVALID_API_KEY");
        }
    }
}

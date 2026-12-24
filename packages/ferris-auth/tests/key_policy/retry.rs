use super::*;
use std::time::{SystemTime, UNIX_EPOCH};

const WINDOW_MS: i64 = 86_400_000;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap()
}

pub(super) async fn assert_rate_limited(f: &Fixture, adapter: Adapter, policy: KeyPolicy, raw: &str) {
    let window_start = now_ms() - 10_000;
    f.db.execute("UPDATE key_scope SET windowStart=?", [window_start])
        .await
        .unwrap();
    let before = now_ms();
    let reply = policy
        .verify_api_key(adapter.key_compiler(), &f.db, raw, "user", &f.org, "workspace", "read")
        .await
        .unwrap();
    let after = now_ms();
    let ms = reply["error"]["details"]["tryAgainIn"].as_i64().unwrap();
    assert!((window_start + WINDOW_MS - after..=window_start + WINDOW_MS - before).contains(&ms));
    assert_eq!(reply, json!({"valid":false,"key":null,"error":{
        "code":"RATE_LIMITED","message":"Rate limit exceeded.","details":{"tryAgainIn":ms}
    }}));
}

mod common;
use common::*;
use ferris_auth::{
    adapters::Adapter,
    plugins::{Issuance, KeyPolicy},
};

fn adapter() -> Adapter {
    #[cfg(feature = "sea-orm")]
    return Adapter::SeaOrm(ferris_auth::adapters::SeaOrmAdapter);
    #[cfg(not(feature = "sea-orm"))]
    Adapter::default()
}
fn policy() -> KeyPolicy {
    KeyPolicy {
        metadata: true,
        refill: true,
        user_sessions: true,
    }
}

#[tokio::test]
async fn atomic_refill_and_ephemeral_identity() {
    run(adapter()).await;
}

#[cfg(feature = "sea-orm")]
#[tokio::test]
async fn atomic_refill_and_ephemeral_identity_direct() {
    run(Adapter::LibSql).await;
}

async fn run(selected: Adapter) {
    let f = setup().await;
    let db = &f.db;
    let sql = selected.key_compiler();
    let p = policy();
    let body = json!({"configId":"user","name":"Demo"});
    let settings = Issuance {
        refill: Some((3, 60000)),
        remaining: Some(1),
        metadata: Some(json!({"env":"demo"})),
    };
    let k = p.issue(sql, db, &f.member, body, settings).await.unwrap();
    assert_eq!(k["metadata"]["env"], "demo");
    assert_eq!(k["remaining"], 1);
    let raw = k["key"].as_str().unwrap();
    let wrong_config = p
        .verify_api_key(sql, db, raw, "organization", &f.org, "workspace", "read")
        .await
        .unwrap();
    assert_eq!(wrong_config["valid"], false);
    assert_eq!(wrong_config["error"]["code"], "INVALID_API_KEY");
    assert!(wrong_config["error"].get("details").is_none());
    assert!(wrong_config["key"].is_null());
    let listed = p
        .call(sql, db, &f.member, "/api-key/list", json!({"configId":"user"}))
        .await
        .unwrap();
    let issued = &listed["apiKeys"][0];
    assert_eq!(issued["remaining"], 1);
    assert_eq!(issued["requestCount"], 0);
    assert!(issued["lastRefillAt"].is_null());
    let check = |action| p.verify(sql, db, raw, "user", &f.org, "workspace", action);
    assert!(
        verify_key(db, raw, "user", &f.org, "workspace", "read")
            .await
            .is_err()
    );
    assert!(
        KeyPolicy::default()
            .session(sql, db, raw, &f.org, "workspace", "read")
            .await
            .is_err()
    );
    assert!(check("write").await.is_err());
    let who = p
        .session(sql, db, raw, &f.org, "workspace", "read")
        .await
        .unwrap();
    assert_eq!(who["userId"], f.user);
    assert_eq!(who["id"], k["id"]);
    assert!(who.get("token").is_none());
    assert_eq!(check("read").await.unwrap_err().code, "USAGE_EXCEEDED");
    db.execute("UPDATE apikey SET createdAt=1,requestCount=10", ())
        .await
        .unwrap();
    assert_eq!(check("read").await.unwrap_err().status, 429);
    retry::assert_rate_limited(&f, selected, p, raw).await;
    let list = p
        .call(
            sql,
            db,
            &f.member,
            "/api-key/list",
            json!({"configId":"user"}),
        )
        .await
        .unwrap();
    let old = &list["apiKeys"][0];
    assert!(old["lastRefillAt"].is_null());
    assert_eq!(old["remaining"], 0);
    assert_eq!(old["requestCount"], 10);
    assert!(old.get("key").is_none());
    db.execute("UPDATE key_scope SET windowStart=1", ())
        .await
        .unwrap();
    let after = check("read").await.unwrap();
    assert_eq!(after["key"]["remaining"], 2);
    assert!(after["key"]["lastRefillAt"].is_string());
    assert_eq!(after["key"]["metadata"]["env"], "demo");
    assert_eq!(check("read").await.unwrap()["key"]["remaining"], 1);
    db.execute("UPDATE user SET banned=1", ()).await.unwrap();
    assert!(
        p.session(sql, db, raw, &f.org, "workspace", "read")
            .await
            .is_err()
    );
}

#[path = "key_policy/boundary.rs"]
mod boundary;
#[path = "key_policy/retry.rs"]
mod retry;

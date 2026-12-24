mod common;
use common::*;
use ferris_auth::{adapters::Adapter, plugins::KeyPolicy};
use serde_json::Value;

#[tokio::test]
async fn expiry_removes_only_the_presented_eligible_key() {
    let f = setup().await;
    let compiler = Adapter::default().key_compiler();
    run(&f, compiler).await;
}

#[cfg(feature = "sea-orm")]
#[tokio::test]
async fn expiry_on_sea_orm() {
    let f = setup().await;
    run(
        &f,
        Adapter::from(ferris_auth::adapters::SeaOrmAdapter).key_compiler(),
    )
    .await;
}

async fn run(f: &Fixture, compiler: impl auth_api_key::Compiler) {
    let db = &f.db;
    let create = |name| {
        auth_api_key::call_with(
            compiler,
            db,
            &f.member,
            "/api-key/create",
            json!({"configId":"user","name":name}),
        )
    };
    let expired = create("Expired").await.unwrap();
    let other = create("Unrelated expired").await.unwrap();
    let disabled = create("Terminal disable").await.unwrap();
    let fresh = create("Fresh").await.unwrap();

    async fn count(db: &Connection, sql: &str, id: &Value) -> i64 {
        db.query(sql, [id.as_str().unwrap()])
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap()
            .get(0)
            .unwrap()
    }

    for k in [&expired, &other, &disabled] {
        db.execute(
            "UPDATE apikey SET expiresAt=1 WHERE id=?",
            [k["id"].as_str().unwrap()],
        )
        .await
        .unwrap();
    }
    let change = json!({"configId":"user","keyId":disabled["id"],"enabled":false});
    auth_api_key::call_with(compiler, db, &f.member, "/api-key/update", change.clone())
        .await
        .unwrap();
    let mut reenable = change;
    reenable["enabled"] = json!(true);
    let denied = auth_api_key::call_with(compiler, db, &f.member, "/api-key/update", reenable)
        .await
        .unwrap_err();
    assert_eq!(denied.code, "KEY_REACTIVATION_FORBIDDEN");

    let verify = |raw, org| {
        KeyPolicy::default().verify_api_key(compiler, db, raw, "user", org, "workspace", "read")
    };
    let raw = expired["key"].as_str().unwrap();
    let wrong = id();
    let absent = json!({"valid":false,"key":null,
        "error":{"code":"INVALID_API_KEY","message":"Invalid API key."}});
    assert_eq!(verify(raw, &wrong).await.unwrap(), absent);
    let count_key = "SELECT count(*) FROM apikey WHERE id=?";
    assert_eq!(count(db, count_key, &expired["id"]).await, 1);
    assert_eq!(
        verify(raw, &f.org).await.unwrap(),
        json!({"valid":false,"key":null,
        "error":{"code":"KEY_EXPIRED","message":"API Key has expired"}})
    );
    assert_eq!(count(db, count_key, &expired["id"]).await, 0);
    assert_eq!(
        count(
            db,
            "SELECT count(*) FROM key_scope WHERE keyId=?",
            &expired["id"]
        )
        .await,
        0
    );
    assert_eq!(verify(raw, &f.org).await.unwrap(), absent);

    assert_eq!(count(db, count_key, &other["id"]).await, 1);
    let disabled_check = verify(disabled["key"].as_str().unwrap(), &f.org)
        .await
        .unwrap();
    assert_eq!(disabled_check["error"]["code"], "KEY_DISABLED");
    assert_eq!(count(db, count_key, &disabled["id"]).await, 1);
    assert_eq!(
        verify(fresh["key"].as_str().unwrap(), &f.org)
            .await
            .unwrap()["valid"],
        true
    );
}

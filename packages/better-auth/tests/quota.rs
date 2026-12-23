mod common;
use common::*;

#[tokio::test]
async fn rejected_claims_leave_both_limits_untouched() {
    let f = setup().await;
    let db = &f.db;
    let data = json!({"configId":"user","name":"Test"});
    let created = call(db, &f.member, "/api-key/create", data).await.unwrap();
    let raw = created["key"].as_str().unwrap();
    // Only the trusted issuer can set a finite budget, never the HTTP caller.
    db.execute("UPDATE apikey SET remaining=11", ())
        .await
        .unwrap();
    let verify = || verify_key(db, raw, "user", &f.org, "workspace", "read");
    for count in 1..=10 {
        let v = verify().await.unwrap();
        assert_eq!(v["key"]["requestCount"], count);
        assert_eq!(v["key"]["remaining"], 11 - count);
    }
    assert_eq!(verify().await.unwrap_err().status, 429);
    db.execute("UPDATE key_scope SET windowStart=1", ())
        .await
        .unwrap();
    let accepted = verify().await.unwrap();
    assert_eq!(accepted["key"]["remaining"], 0);
    assert_eq!(accepted["key"]["requestCount"], 1);
    assert_eq!(verify().await.unwrap_err().code, "USAGE_EXCEEDED");
    let r = db
        .query("SELECT remaining,requestCount FROM apikey", ())
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert_eq!((r.get::<i64>(0).unwrap(), r.get::<i64>(1).unwrap()), (0, 1));
}

#[tokio::test]
async fn unsupported_refill_and_browser_quota_are_rejected() {
    let f = setup().await;
    let data = json!({"configId":"user","name":"Test","remaining":99});
    assert!(
        call(&f.db, &f.member, "/api-key/create", data)
            .await
            .is_err()
    );
    let data = json!({"configId":"user","name":"Test"});
    let key = call(&f.db, &f.member, "/api-key/create", data)
        .await
        .unwrap();
    let raw = key["key"].as_str().unwrap();
    f.db.execute("UPDATE apikey SET remaining=1,refillAmount=1", ())
        .await
        .unwrap();
    assert!(
        verify_key(&f.db, raw, "user", &f.org, "workspace", "read")
            .await
            .is_err()
    );
}

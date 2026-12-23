mod common;
use common::*;
const CREATE: &str = "/api-key/create";
const DELETE: &str = "/api-key/delete";
#[tokio::test]
async fn org_permissions_and_revocation() {
    let f = setup().await;
    let db = &f.db;
    let body = json!({"configId":"organization","name":"Test","organizationId":f.org});
    for actor in [&f.admin, &f.member] {
        assert_eq!(
            call(db, actor, CREATE, body.clone())
                .await
                .unwrap_err()
                .code,
            "INSUFFICIENT_API_KEY_PERMISSIONS"
        );
    }
    let result = call(db, &f.owner, CREATE, body.clone()).await.unwrap();
    let raw = result["key"].as_str().unwrap();
    let org = &f.org;
    let auth = verify_key(db, raw, "organization", org, "workspace", "write").await;
    assert_eq!(auth.unwrap_err().code, "KEY_NOT_FOUND");
    assert!(
        verify_key(db, raw, "organization", &id(), "workspace", "read")
            .await
            .is_err()
    );
    assert!(
        verify_key(db, raw, "user", org, "workspace", "read")
            .await
            .is_err()
    );
    let v = verify_key(db, raw, "organization", org, "workspace", "read")
        .await
        .unwrap();
    assert_eq!(v["key"]["requestCount"], 1);
    assert!(!v.to_string().contains(raw));
    let list = call(db, &f.owner, "/api-key/list", body.clone())
        .await
        .unwrap();
    assert_eq!(list["total"], 1);
    let stored = db
        .query("SELECT key FROM apikey", ())
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap()
        .get::<String>(0)
        .unwrap();
    assert!(
        stored != raw && !list.to_string().contains(raw) && !list.to_string().contains(&stored)
    );
    let del = json!({"configId":"organization","keyId":result["id"]});
    call(db, &f.owner, DELETE, del).await.unwrap();
    assert_eq!(
        verify_key(db, raw, "organization", org, "workspace", "read")
            .await
            .unwrap_err()
            .code,
        "INVALID_API_KEY"
    );
}
#[tokio::test]
async fn limits_and_expiry() {
    let f = setup().await;
    let db = &f.db;
    let mut b = json!({"configId":"user","name":"Test","permissions":{"workspace":["write"]}});
    assert_eq!(
        call(db, &f.member, CREATE, b.clone())
            .await
            .unwrap_err()
            .code,
        "SERVER_ONLY_PROPERTY"
    );
    b.as_object_mut().unwrap().remove("permissions");
    let v = call(db, &f.member, CREATE, b).await.unwrap();
    let raw = v["key"].as_str().unwrap();
    let verify = || verify_key(db, raw, "user", &f.org, "workspace", "read");
    for _ in 0..10 {
        verify().await.unwrap();
    }
    assert_eq!(verify().await.unwrap_err().status, 429);
    db.execute("UPDATE key_scope SET windowStart=1", ())
        .await
        .unwrap();
    assert_eq!(verify().await.unwrap()["key"]["requestCount"], 1);
    db.execute("UPDATE apikey SET expiresAt=1", ())
        .await
        .unwrap();
    assert_eq!(verify().await.unwrap_err().code, "KEY_EXPIRED");
}

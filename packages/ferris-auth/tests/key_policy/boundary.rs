use super::*;

#[tokio::test]
async fn opt_in_only_and_no_organization_login() {
    run(adapter()).await;
}

#[cfg(feature = "sea-orm")]
#[tokio::test]
async fn opt_in_only_and_no_organization_login_direct() {
    run(Adapter::LibSql).await;
}

async fn run(selected: Adapter) {
    let f = setup().await;
    let db = &f.db;
    let sql = selected.key_compiler();
    let p = policy();
    let create = "/api-key/create";
    for b in [
        json!({"configId":"user","name":"Test","refillAmount":10,"refillInterval":5}),
        json!({"configId":"user","name":"Test","metadata":{"private":true}}),
    ] {
        assert_eq!(
            p.call(sql, db, &f.member, create, b)
                .await
                .unwrap_err()
                .code,
            "SERVER_ONLY_PROPERTY"
        );
    }
    for s in [
        Issuance {
            refill: Some((1, 0)),
            ..Default::default()
        },
        Issuance {
            metadata: Some(json!("invalid")),
            ..Default::default()
        },
    ] {
        assert!(
            p.issue(
                sql,
                db,
                &f.member,
                json!({"configId":"user","name":"Demo"}),
                s
            )
            .await
            .is_err()
        );
    }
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
    assert_eq!(list, json!({"apiKeys":[],"total":0}));
    let o = json!({"configId":"organization","organizationId":f.org,"name":"Test"});
    let key = p
        .issue(
            sql,
            db,
            &f.owner,
            o,
            Issuance {
                refill: Some((2, 3600000)),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let raw = key["key"].as_str().unwrap();
    assert!(
        p.session(sql, db, raw, &f.org, "workspace", "read")
            .await
            .is_err()
    );
    let check = |org| p.verify_api_key(sql, db, raw, "organization", org, "workspace", "read");
    assert_eq!(
        check("elsewhere").await.unwrap(),
        json!({"valid":false,"key":null,"error":{"code":"INVALID_API_KEY","message":"Invalid API key."}})
    );
    let accepted = check(&f.org).await.unwrap();
    assert_eq!(accepted["valid"], true);
    assert_eq!(accepted["key"]["remaining"], 1);
    assert_eq!(accepted["key"]["requestCount"], 1);
    assert!(accepted["key"].get("key").is_none());
    assert_eq!(check(&f.org).await.unwrap()["key"]["remaining"], 0);
    let denied = check(&f.org).await.unwrap();
    assert_eq!(denied["valid"], false);
    assert_eq!(denied["error"]["code"], "USAGE_EXCEEDED");
}

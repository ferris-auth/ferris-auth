use super::*;
#[path = "key_owner.rs"]
mod key_owner;
use auth_api_key::connection::Connection;
use ferris_auth::adapters::Adapter;
use sea_orm::{DbBackend, Statement};

async fn execute(c: &Connection, sql: &str) {
    assert_eq!(
        c.execute_pg(Statement::from_string(DbBackend::Postgres, sql))
            .await
            .unwrap(),
        1
    );
}

pub(super) async fn check(app: &Router, cookie: &str, db: &Postgres, org: &str) {
    let me = send(app, cookie, "get-session", Value::Null, 200).await.0;
    let session = me["session"]["id"].as_str().unwrap();
    let c = db.connection().unwrap();
    let adapter: Adapter = SeaOrmAdapter.into();
    let sql = adapter.key_compiler();
    let policy = KeyPolicy {
        metadata: true,
        refill: true,
        user_sessions: true,
    };
    let input = json!({"configId":"user","name":"Scoped policy"});
    let settings = Issuance {
        remaining: Some(1),
        refill: Some((3, 60_000)),
        metadata: Some(json!({"purpose":"fixture"})),
    };
    let k = policy
        .issue(sql, &c, session, input, settings)
        .await
        .unwrap();
    let key = k["key"].as_str().unwrap();
    let check =
        |scope, action| policy.verify_api_key(sql, &c, key, "user", scope, "workspace", action);
    assert_eq!(k["metadata"], json!({"purpose":"fixture"}));
    let foreign = uuid::Uuid::now_v7().to_string();
    assert_eq!(check(&foreign, "read").await.unwrap()["valid"], false);
    assert_eq!(check(org, "write").await.unwrap()["valid"], false);
    let identity = policy
        .session(sql, &c, key, org, "workspace", "read")
        .await
        .unwrap();
    assert_eq!(identity["userId"], me["user"]["id"]);
    assert_eq!(identity["organizationId"], org);
    assert!(identity.get("token").is_none());
    assert_eq!(
        check(org, "read").await.unwrap()["error"]["code"],
        "USAGE_EXCEEDED"
    );
    execute(&c, r#"UPDATE apikey SET "createdAt"=1,"requestCount"=10"#).await;
    assert_eq!(
        check(org, "read").await.unwrap()["error"]["code"],
        "RATE_LIMITED"
    );
    let query = json!({"configId":"user","id":k["id"]});
    let before = policy
        .call(sql, &c, session, "/api-key/get", query)
        .await
        .unwrap();
    assert_eq!(before["remaining"], 0);
    assert!(before["lastRefillAt"].is_null());
    execute(&c, r#"UPDATE key_scope SET "windowStart"=1"#).await;
    let renewed = check(org, "read").await.unwrap();
    assert_eq!(renewed["key"]["remaining"], 2);
    assert_eq!(renewed["key"]["requestCount"], 1);
    assert!(renewed["key"]["lastRefillAt"].is_string());
    assert_eq!(check(org, "read").await.unwrap()["key"]["remaining"], 1);

    let route = "api-key/delete";
    let id = &k["id"];
    let del = json!({"configId":"user","keyId":id});
    send(app, "", route, del.clone(), 401).await;
    key_owner::foreign_delete(app, cookie, db, session, &del).await;
    send(
        app,
        cookie,
        route,
        json!({"configId":"user","keyId":id,"organizationId":foreign}),
        403,
    )
    .await;
    send(
        app,
        cookie,
        route,
        json!({"configId":"organization","keyId":id}),
        404,
    )
    .await;
    assert_eq!(check(org, "read").await.unwrap()["valid"], true);
    assert_eq!(
        send(app, cookie, route, del.clone(), 200).await.0,
        json!({"success":true})
    );
    key_owner::missing(app, cookie, &del).await;
    assert_eq!(check(org, "read").await.unwrap()["valid"], false);
    let list = send(app, cookie, "api-key/list?configId=user", Value::Null, 200)
        .await
        .0;
    assert_eq!(list, json!({"apiKeys":[],"total":0}));
}

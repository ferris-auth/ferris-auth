#![cfg(feature = "sea-orm")]
mod protocol;
use ferris_auth::provider::{
    Account, ClientAction, ManagedClient, ResourceAction, ResourcePolicy, Service,
};
use protocol::*;
use serde_json::{Value, json};

fn profile(allow_link: bool) -> Service {
    let permit: ResourcePolicy = if allow_link {
        |_: &Account, action, _: Option<&str>| matches!(action, ResourceAction::Link(_))
    } else {
        |_: &Account, _, _: Option<&str>| false
    };
    service()
        .client_privileges(|a, action, _, _| a.home && action == ClientAction::AdminCreate)
        .resource_privileges(permit)
        .admin_client_default_resource()
}

#[tokio::test]
async fn admin_create_links_only_the_explicit_default_resource() {
    let svc = profile(true);
    let (_dir, db, app) = with_service(svc.clone()).await;
    let h = headers(&login(&app).await);
    let resource = format!("{}/mcp", origin());
    let mut body = json!({"client_name":"Fixture","redirect_uris":[REDIRECT],
        "token_endpoint_auth_method":"none","scope":"mcp:read"});
    for empty in [false, true] {
        if empty {
            body["resources"] = json!([]);
        }
        let reply = svc
            .manage_client(&db, &h, ManagedClient::Create(body.clone()))
            .await;
        assert_eq!(reply.status(), 201);
        let bytes = axum::body::to_bytes(reply.into_body(), 8192).await.unwrap();
        let value: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(value["resources"], json!([resource]));
        assert!(value.get("client_secret").is_none());
        let key = value["client_id"].as_str().unwrap();
        let sql = "SELECT resourceId FROM oauthClientResource WHERE clientId = ?";
        let mut rows = db.query(sql, [key]).await.unwrap();
        assert_eq!(
            rows.next()
                .await
                .unwrap()
                .unwrap()
                .get::<String>(0)
                .unwrap(),
            resource
        );
        assert!(rows.next().await.unwrap().is_none());
        drop(rows);
        send(&app, &authorize().replace(CLIENT, key), "", "", None)
            .await
            .check(400);
    }
    body["resources"] = json!(["https://other.example.test/mcp"]);
    assert_eq!(
        svc.manage_client(&db, &h, ManagedClient::Create(body.clone()))
            .await
            .status(),
        400
    );
    db.execute("UPDATE oauthResource SET disabled = 1", ())
        .await
        .unwrap();
    body["resources"] = json!([]);
    assert_eq!(
        svc.manage_client(&db, &h, ManagedClient::Create(body))
            .await
            .status(),
        400
    );
    assert_eq!(count(&db, "SELECT COUNT(*) FROM oauthClient").await, 3);
    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM oauthClientResource").await,
        3
    );
}

#[tokio::test]
async fn admin_create_does_not_write_when_link_policy_denies() {
    let svc = profile(false);
    let (_dir, db, app) = with_service(svc.clone()).await;
    let h = headers(&login(&app).await);
    let body = json!({"redirect_uris":[REDIRECT],"token_endpoint_auth_method":"none",
        "scope":"mcp:read"});
    let denied = svc
        .manage_client(&db, &h, ManagedClient::Create(body))
        .await;
    assert_eq!(denied.status(), 401);
    assert_eq!(count(&db, "SELECT COUNT(*) FROM oauthClient").await, 1);
    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM oauthClientResource").await,
        1
    );
}

fn headers(cookie: &str) -> axum::http::HeaderMap {
    let mut h = axum::http::HeaderMap::new();
    h.insert("origin", origin().parse().unwrap());
    h.insert("cookie", cookie.parse().unwrap());
    h
}

async fn count(db: &libsql::Connection, sql: &str) -> i64 {
    let mut rows = db.query(sql, ()).await.unwrap();
    rows.next().await.unwrap().unwrap().get(0).unwrap()
}

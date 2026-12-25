#![cfg(feature = "sea-orm")]
mod protocol;
use protocol::*;
use serde_json::json;
#[path = "protocol/authorize.rs"]
mod authorize_post;
#[path = "protocol/authorize_redirects.rs"]
mod authorize_redirects;
#[path = "protocol/clients.rs"]
mod clients;
#[path = "protocol/confidential.rs"]
mod confidential;
#[path = "protocol/consents.rs"]
mod consents;
#[path = "protocol/continuation.rs"]
mod continuation;
#[path = "protocol/handler.rs"]
mod handler;
#[path = "protocol/host.rs"]
mod host;
#[path = "protocol/machines.rs"]
mod machines;
#[path = "protocol/negative.rs"]
mod negative;
#[path = "protocol/oidc.rs"]
mod oidc;
#[cfg(feature = "postgres")]
#[path = "protocol/postgres.rs"]
mod postgres;
#[path = "protocol/register.rs"]
mod register;
#[path = "protocol/resources.rs"]
mod resources;
#[path = "protocol/rotation.rs"]
mod rotation;

#[tokio::test]
async fn current_authority_and_grant_lifetime() {
    let (_dir, c, app) = local().await;
    let cookie = login(&app).await;
    contract(&app, &cookie).await;
    let live = issue(&app, &cookie).await;
    call(&app, &live, 200).await;
    c.execute("DELETE FROM oauthConsent", ()).await.unwrap();
    call(&app, &live, 401).await;
    let next = issue(&app, &cookie).await;
    call(&app, &live, 401).await;
    call(&app, &next, 200).await;
    c.execute("UPDATE oauthClient SET disabled=1", ())
        .await
        .unwrap();
    call(&app, &next, 401).await;
    c.execute("UPDATE oauthClient SET disabled=0", ())
        .await
        .unwrap();
    c.execute("UPDATE oauthAccessToken SET expiresAt=0", ())
        .await
        .unwrap();
    call(&app, &next, 401).await;
    let latest = issue(&app, &cookie).await;
    c.execute("DELETE FROM member", ()).await.unwrap();
    call(&app, &latest, 401).await;
}

async fn contract(app: &axum::Router, cookie: &str) {
    let metadata = send(
        app,
        "/.well-known/oauth-authorization-server/api/auth",
        "",
        "",
        None,
    )
    .await;
    assert_eq!(metadata.value()["issuer"], format!("{}/api/auth", origin()));
    let path = "/.well-known/oauth-protected-resource/mcp";
    assert_eq!(
        send(app, path, "", "", None).await.value()["resource"],
        format!("{}/mcp", origin())
    );
    let s = send(app, "/api/auth/token", cookie, "", None).await.value();
    let session = s["token"].as_str().unwrap();
    for path in ["/api/auth/verify", "/api/auth/sign"] {
        let r = send(app, path, "", "", Some(s.to_string())).await;
        assert_eq!(r.0, 404);
    }
    call(app, session, 401).await;
    consent(app, cookie, false).await;
    let raw = issue(app, cookie).await;
    let keep = issue(app, cookie).await;
    let v = rpc(
        app,
        &raw,
        "initialize",
        json!({"protocolVersion":"2025-11-25"}),
        200,
    )
    .await;
    assert_eq!(v.value()["result"]["protocolVersion"], "2025-11-25");
    let names = rpc(app, &raw, "tools/list", json!({}), 200).await.value();
    assert_eq!(names["result"]["tools"][0]["name"], "example.summary");
    call(app, &raw, 200).await;
    for hint in ["&token_type_hint=access_token", ""] {
        let data = format!("client_id={CLIENT}&token={raw}{hint}");
        let r = send(app, "/api/auth/oauth2/revoke", "", "", Some(data)).await;
        r.check(200);
        assert!(r.2.is_empty());
        call(app, &raw, 401).await;
        call(app, &keep, 200).await;
    }
}

#[path = "protocol/wire.rs"]
mod wire;
#[path = "protocol/configured_scope.rs"]
mod configured_scope;

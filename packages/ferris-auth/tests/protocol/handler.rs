use super::*;
use ferris_auth::provider::{Account, Connection, McpRequest, Service, Tool, ToolResult};
use std::sync::atomic::{AtomicUsize, Ordering};

static CALLED: AtomicUsize = AtomicUsize::new(0);
fn handler<'a>(_: &'a Connection, a: &'a Account, r: McpRequest) -> ToolResult<'a> {
    CALLED.fetch_add(1, Ordering::SeqCst);
    Box::pin(async move {
        if r.jsonrpc != "2.0" || r.method != "ping" || !a.home {
            return None;
        }
        Some(json!({"jsonrpc":"2.0","id":r.id,"result":{"role":a.role}}))
    })
}

#[tokio::test]
async fn protected_requests_check_current_grant() {
    assert!(service().protected_handler(handler).is_err());
    let svc = bare().protected_handler(handler).unwrap();
    assert!(svc.clone().protected_handler(handler).is_err());
    let (_d, c, app) = with_service(svc).await;
    let cookie = login(&app).await;
    let r = rpc(&app, "", "ping", json!({}), 401).await;
    assert!(
        r.1["www-authenticate"]
            .to_str()
            .unwrap()
            .contains("scope=\"mcp:read\"")
    );
    let t = issue(&app, &cookie).await;
    let r = rpc(&app, &t, "ping", json!({}), 200).await;
    assert_eq!(r.value()["result"]["role"], "owner");
    c.execute("UPDATE oauthAccessToken SET scopes='[]'", ())
        .await
        .unwrap();
    rpc(&app, &t, "ping", json!({}), 401).await;
    let token = issue(&app, &cookie).await;
    c.execute("DELETE FROM member", ()).await.unwrap();
    rpc(&app, &token, "ping", json!({}), 401).await;
    assert_eq!(CALLED.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn metadata_matches_active_profile() {
    let svc = service();
    let d = svc.oauth_server_config().unwrap();
    let (_d, _, app) = with_service(svc).await;
    for path in [
        "/.well-known/oauth-authorization-server",
        "/.well-known/oauth-authorization-server/api/auth",
        "/api/auth/.well-known/oauth-authorization-server",
    ] {
        let r = send(&app, path, "", "", None).await;
        r.check(200);
        assert_eq!(r.value(), d);
    }
    assert_eq!(d["grant_types_supported"], json!(["authorization_code"]));
    assert_eq!(d["code_challenge_methods_supported"], json!(["S256"]));
    assert_eq!(d["response_modes_supported"], json!(["query"]));
    assert!(d.get("registration_endpoint").is_none());
    for grant in ["refresh_token", "client_credentials"] {
        let data = form("dummy").replace("authorization_code", grant);
        let r = exchange(&app, data).await;
        r.check(400);
        assert_eq!(r.value()["error"], "unsupported_grant_type");
    }
}

#[tokio::test]
async fn default_revocation_matches_public_error_envelope() {
    let svc = Service::new(&origin(), &uuid::Uuid::now_v7().to_string(), &[9; 32])
        .unwrap()
        .client(
            CLIENT,
            REDIRECT,
            &format!("{}/mcp", origin()),
            "mcp:read",
            |a| a.home,
        )
        .unwrap()
        .with_tool(Tool {
            name: "example.summary",
            description: "Summary",
            run: |_, _| Box::pin(async { Some(json!({"count":1})) }),
        })
        .unwrap();
    let (_d, _, app) = with_service(svc).await;
    let cookie = login(&app).await;
    let token = issue(&app, &cookie).await;
    let r = send(
        &app,
        "/api/auth/oauth2/revoke",
        "",
        "",
        Some(format!("client_id={CLIENT}&token={token}")),
    )
    .await;
    r.check(400);
    assert_eq!(
        r.value(),
        json!({
            "error":"unsupported_token_type",
            "error_description":"JWT access tokens are self-contained and cannot be revoked server-side"
        })
    );
    rpc(&app, &token, "ping", json!({}), 200).await;
}

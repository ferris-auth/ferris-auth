use super::*;
use ferris_auth::provider::{MachineGrant, Service, Tool};

#[tokio::test]
async fn resource_accepts_only_the_scope_configured_by_the_consumer() {
    let scope = "fixture:observe";
    let seed = [41; 32];
    let origin = origin();
    let kid = uuid::Uuid::now_v7().to_string();
    let builder = || Service::new(&origin, &kid, &seed).unwrap();
    let resource = format!("{origin}/mcp");
    assert!(
        builder()
            .client(CLIENT, REDIRECT, &resource, "invalid\"scope", |_| true)
            .is_err()
    );
    let registered = builder()
        .client(CLIENT, REDIRECT, &resource, scope, |a| {
            a.home && a.role == "owner"
        })
        .unwrap();
    let machine = |permission: &str| MachineGrant {
        client: "fixture-machine".into(),
        organization: "fixture-org".into(),
        resource: format!("{origin}/machine"),
        scopes: vec![permission.into()],
    };
    assert!(registered.clone().machine_grant(machine(scope)).is_err());
    assert!(
        registered
            .clone()
            .machine_grant(machine("machine:observe"))
            .is_ok()
    );
    let service = registered
        .with_tool(Tool {
            name: "example.summary",
            description: "Summary",
            run: |_, _| Box::pin(async { Some(json!({"count":1})) }),
        })
        .unwrap();
    let (_dir, _db, app) = with_service(service).await;
    let metadata = send(
        &app,
        "/.well-known/oauth-protected-resource/mcp",
        "",
        "",
        None,
    )
    .await;
    metadata.check(200);
    assert_eq!(metadata.value()["scopes_supported"], json!([scope]));
    let challenge = rpc(&app, "", "ping", json!({}), 401).await;
    assert!(
        challenge.1["www-authenticate"]
            .to_str()
            .unwrap()
            .contains("scope=\"fixture:observe\"")
    );
    let cookie = login(&app).await;
    let wrong = send(&app, &authorize_scope("mcp:read"), &cookie, "", None).await;
    wrong.check(400);
    let code = consent_scope(&app, &cookie, true, scope).await;
    let token = exchange(&app, form(&code)).await;
    token.check(200);
    let body = token.value();
    assert_eq!(body["scope"], scope);
    call(&app, body["access_token"].as_str().unwrap(), 200).await;
}

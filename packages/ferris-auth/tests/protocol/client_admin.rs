use super::*;
#[tokio::test]
async fn server_only_management() {
    let svc = service().client_privileges(|a, action, _, _| {
        a.home
            && matches!(
                action,
                ClientAction::AdminCreate | ClientAction::AdminUpdate
            )
    });
    let (_d, c, app) = with_service(svc.clone()).await;
    let cookie = login(&app).await;
    let data = Some(input().to_string());
    assert_eq!(
        send(
            &app,
            "/api/auth/admin/oauth2/create-client",
            &cookie,
            "",
            data.clone()
        )
        .await
        .0,
        404
    );
    send(&app, CREATE, &cookie, "", data).await.check(401);
    let mut h = axum::http::HeaderMap::new();
    h.insert("origin", origin().parse().unwrap());
    h.insert("cookie", cookie.parse().unwrap());
    let req = async |cmd, status| {
        let r = svc.manage_client(&c, &h, cmd).await;
        assert_eq!(r.status(), status);
        if !r.status().is_success() {
            return Value::Null;
        }
        serde_json::from_slice(&axum::body::to_bytes(r.into_body(), 8192).await.unwrap()).unwrap()
    };
    let v = req(ManagedClient::Create(input()), 201).await;
    for key in ["client_name", "redirect_uris", "token_endpoint_auth_method", "scope"] {
        assert_eq!(v[key], input()[key]);
    }
    assert!(v["client_id"].as_str().is_some_and(|id| !id.is_empty()));
    assert!(v.get("client_secret").is_none());
    assert_eq!(v["resources"], json!([]));
    let update = || ManagedClient::Update {
        client_id: v["client_id"].as_str().unwrap().into(),
        update: json!({"disabled":true}),
    };
    let out = req(update(), 200).await;
    assert_eq!(out["disabled"], true);
    assert_eq!(out["client_credentials_scopes"], json!([]));
    c.execute("DELETE FROM member", ()).await.unwrap();
    req(update(), 401).await;
}

#[tokio::test]
async fn dynamic_requires_session_and_policy() {
    let url = "/api/auth/oauth2/register";
    let svc = service().client_privileges(|a, _, _, _| a.home);
    let (_d, _, app) = with_service(svc.clone()).await;
    let cookie = login(&app).await;
    let data = Some(input().to_string());
    send(&app, url, &cookie, "", data.clone()).await.check(403);
    let svc = svc.dynamic_registration();
    assert_eq!(
        svc.oauth_server_config().unwrap()["registration_endpoint"],
        format!("{}{url}", origin())
    );
    let (_d, _, app) = with_service(svc).await;
    send(&app, url, "", "", data.clone()).await.check(401);
    let cookie = login(&app).await;
    let r = send(&app, url, &cookie, "", data).await;
    r.check(201);
    assert!(r.value().get("client_secret").is_none());
    let mut bad = input();
    bad["grant_types"] = json!(["client_credentials"]);
    send(&app, url, &cookie, "", Some(bad.to_string()))
        .await
        .check(400);
}

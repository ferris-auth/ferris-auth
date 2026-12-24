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

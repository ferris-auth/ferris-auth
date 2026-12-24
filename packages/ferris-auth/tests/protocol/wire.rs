use super::*;
#[tokio::test]
async fn bearer_discovery_and_challenge() {
    let (_d, _, app) = local().await;
    let url = "/.well-known/oauth-protected-resource/mcp";
    let r = send(&app, url, "", "", None).await;
    r.check(200);
    assert_eq!(
        r.value(),
        json!({"resource":format!("{}/mcp",origin()),
        "authorization_servers":[format!("{}/api/auth",origin())],
        "scopes_supported":["mcp:read"],"bearer_methods_supported":["header"]})
    );
    for (raw, prefix, message) in [
        ("", "", "missing authorization header"),
        (
            "synthetic",
            r#"error="invalid_token", error_description="no token payload", "#,
            "no token payload",
        ),
    ] {
        let r = rpc(&app, raw, "ping", json!({}), 401).await;
        assert_eq!(
            r.1["www-authenticate"],
            format!(
                r#"Bearer {prefix}resource_metadata="{}{url}", scope="mcp:read""#,
                origin()
            )
        );
        assert_eq!(r.1["access-control-expose-headers"], "WWW-Authenticate");
        assert_eq!(
            r.value(),
            json!({"jsonrpc":"2.0","id":null,"error":{"code":-32000,"message":message}})
        );
    }
}

#[tokio::test]
async fn consent_shapes_and_errors() {
    let (_d, c, app) = with_service(service().self_service()).await;
    let path = "/api/auth/oauth2/get-consents";
    let r = send(&app, path, "", "", None).await;
    r.check(401);
    assert_eq!(
        r.value(),
        json!({"message":"Unauthorized","code":"UNAUTHORIZED"})
    );
    let cookie = login(&app).await;
    let t = issue(&app, &cookie).await;
    let list = send(&app, path, &cookie, "", None).await.value();
    let item = &list[0];
    assert_eq!(item["createdAt"], item["updatedAt"]);
    assert!(item["createdAt"].as_str().unwrap().ends_with(".000Z"));
    assert!(item.get("requestedUserInfoClaims").unwrap().is_null());
    let get = "/api/auth/oauth2/get-consent";
    let r = send(&app, get, &cookie, "", None).await;
    r.check(400);
    assert_eq!(
        r.value(),
        json!({"message":"[query.id] Invalid input: expected string, received undefined","code":"VALIDATION_ERROR"})
    );
    for (id, msg) in [("", "missing id parameter"), ("absent", "no consent")] {
        let r = send(&app, &format!("{get}?id={id}"), &cookie, "", None).await;
        r.check(404);
        assert_eq!(
            r.value(),
            json!({"error":"not_found","error_description":msg})
        );
    }
    let body = json!({"id":item["id"],"update":{"scopes":["admin"]}});
    let r = send(
        &app,
        "/api/auth/oauth2/update-consent",
        &cookie,
        "",
        Some(body.to_string()),
    )
    .await;
    r.check(400);
    assert_eq!(
        r.value(),
        json!({"error":"invalid_request","error_description":"unable to provide scopes to null"})
    );
    call(&app, &t, 200).await;
    c.execute(
        "UPDATE oauthConsent SET createdAt=1700000000123, requestedUserInfoClaims='[\"name\"]'",
        (),
    )
    .await
    .unwrap();
    let list = send(&app, path, &cookie, "", None).await.value();
    assert_eq!(list[0]["createdAt"], "2023-11-14T22:13:20.123Z");
    assert_eq!(list[0]["requestedUserInfoClaims"], json!(["name"]));
}

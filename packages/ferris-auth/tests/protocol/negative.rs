use super::*;
#[tokio::test]
async fn require_exact_and_single_use() {
    let (_d, c, app) = local().await;
    let cookie = login(&app).await;
    let initial = send(&app, &authorize(), "", "", None).await;
    assert!(initial.2.contains("Sign in required") && !initial.2.contains("approval"));
    for word in [
        "response_type",
        "client_id",
        "redirect_uri",
        "state",
        "resource",
        "scope",
        "code_challenge_method",
        "code_challenge",
    ] {
        let bad = authorize().replace(&format!("{word}="), &format!("{word}=x"));
        if word != "state" {
            assert_eq!(send(&app, &bad, &cookie, "", None).await.0, 400)
        }
        let repeated = format!("{}&{word}=x", authorize());
        assert_eq!(send(&app, &repeated, &cookie, "", None).await.0, 400)
    }
    for suffix in ["", "&prompt=consent"] {
        let url = format!("{}{suffix}", authorize());
        let r = send(&app, &url, &cookie, "", None).await;
        r.check(200);
        assert!(r.2.contains("name=\"approval\"") && !r.1.contains_key("location"));
    }
    for suffix in [
        "prompt=none",
        "prompt=",
        "prompt=login",
        "prompt=consent+none",
        "prompt=consent&prompt=consent",
        "unregistered=consent",
    ] {
        let url = format!("{}&{suffix}", authorize());
        send(&app, &url, &cookie, "", None).await.check(400);
    }
    let code = consent(&app, &cookie, true).await;
    let data = form(&code);
    for word in [
        "code",
        "client_id",
        "resource",
        "redirect_uri",
        "grant_type",
        "code_verifier",
    ] {
        let bad = data.replace(&format!("{word}="), &format!("{word}=x"));
        exchange(&app, bad).await.check(400);
    }
    let (a, b) = tokio::join!(exchange(&app, data.clone()), exchange(&app, data));
    let mut statuses = [a.0, b.0];
    statuses.sort();
    assert_eq!(statuses, [200, 400]);
    let bad = "not-a-jwt";
    let r = rpc(&app, bad, "ping", json!({}), 401).await;
    assert!(
        r.1["www-authenticate"]
            .to_str()
            .unwrap()
            .contains("oauth-protected-resource/mcp")
    );
    let raw = issue(&app, &cookie).await;
    let params = json!({"name":"example.summary","arguments":{"organizationId":"other"}});
    let r = rpc(&app, &raw, "tools/call", params, 200).await;
    assert_eq!(r.value()["error"]["code"], -32602);
    let mut rows = c
        .query("SELECT token FROM oauthAccessToken", ())
        .await
        .unwrap();
    while let Some(r) = rows.next().await.unwrap() {
        assert_eq!(r.get::<String>(0).unwrap().len(), 43);
    }
    drop(rows);
    let code = consent(&app, &cookie, true).await;
    c.execute("UPDATE verification SET expiresAt=0", ())
        .await
        .unwrap();
    exchange(&app, form(&code)).await.check(400);
    c.execute("UPDATE user SET banned=1", ()).await.unwrap();
    call(&app, &raw, 401).await;
}

#[tokio::test]
async fn logout_ends_access_even_for_unexpired_jwts() {
    let (_dir, _db, app) = local().await;
    let cookie = login(&app).await;
    let raw = issue(&app, &cookie).await;
    let r = send(&app, "/api/auth/sign-out", &cookie, "", Some("{}".into())).await;
    assert!(r.0 < 300);
    call(&app, &raw, 401).await;
}

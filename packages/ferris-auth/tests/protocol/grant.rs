use super::*;
use auth_oauth_provider::Url;
use sha2::{Digest, Sha256};
pub fn verifier() -> String {
    "p".repeat(64)
}
pub fn authorize() -> String {
    authorize_scope("mcp:read")
}
pub fn authorize_scope(scope: &str) -> String {
    let pkce = B64.encode(Sha256::digest(verifier().as_bytes()));
    let query = serde_urlencoded::to_string([
        ("client_id", CLIENT),
        ("resource", &format!("{}/mcp", origin())),
        ("redirect_uri", REDIRECT),
        ("response_type", "code"),
        ("scope", scope),
        ("state", "fixture"),
        ("code_challenge", &pkce),
        ("code_challenge_method", "S256"),
    ])
    .unwrap();
    format!("/api/auth/oauth2/authorize?{query}")
}
pub async fn consent(app: &Router, cookie: &str, allow: bool) -> String {
    consent_scope(app, cookie, allow, "mcp:read").await
}
pub async fn consent_scope(app: &Router, cookie: &str, allow: bool, scope: &str) -> String {
    let page = send(app, &authorize_scope(scope), cookie, "", None).await;
    page.check(200);
    let marker = "name=\"approval\" value=\"";
    let ticket = page
        .2
        .split_once(marker)
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let form = format!("approval={ticket}&accept={allow}");
    let path = "/api/auth/oauth2/consent";
    let r = send(app, path, cookie, "", Some(form.clone())).await;
    r.check(303);
    send(app, path, cookie, "", Some(form)).await.check(400);
    let url = Url::parse(r.1["location"].to_str().unwrap()).unwrap();
    assert_eq!(
        url.origin().ascii_serialization(),
        "https://client.example.test"
    );
    let params = url
        .query_pairs()
        .collect::<std::collections::HashMap<_, _>>();
    assert_eq!(params["state"], "fixture");
    if allow {
        params["code"].to_string()
    } else {
        assert_eq!(params["error"], "access_denied");
        assert!(!params.contains_key("code"));
        String::new()
    }
}
pub fn form(code: &str) -> String {
    serde_urlencoded::to_string([
        ("grant_type", "authorization_code"),
        ("client_id", CLIENT),
        ("code", code),
        ("code_verifier", &verifier()),
        ("resource", &format!("{}/mcp", origin())),
        ("redirect_uri", REDIRECT),
    ])
    .unwrap()
}
pub async fn exchange(app: &Router, form: String) -> Reply {
    send(app, "/api/auth/oauth2/token", "", "", Some(form)).await
}
pub async fn issue(app: &Router, cookie: &str) -> String {
    let data = form(&consent(app, cookie, true).await);
    let r = exchange(app, data.clone()).await;
    r.check(200);
    let replay = exchange(app, data).await;
    replay.check(400);
    assert_eq!(
        replay.value(),
        json!({"error":"invalid_grant","error_description":"invalid code"})
    );
    let v = r.value();
    assert_eq!(v["expires_in"], 300);
    assert_eq!(v["scope"], "mcp:read");
    assert!(v.get("refresh_token").is_none());
    let raw = v["access_token"].as_str().unwrap();
    let body = B64.decode(raw.split('.').nth(1).unwrap()).unwrap();
    let claims: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v["expires_at"], claims["exp"]);
    assert_eq!(
        v["expires_at"].as_i64().unwrap() - claims["iat"].as_i64().unwrap(),
        300
    );
    raw.into()
}

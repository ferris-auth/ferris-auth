use super::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use ferris_auth::provider::Service;
use serde_json::Value;

const INFO: &str = "/api/auth/oauth2/userinfo";
fn service_id() -> Service {
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).unwrap();
    Service::new(&origin(), &uuid::Uuid::now_v7().to_string(), &seed)
        .unwrap()
        .openid_client(CLIENT, REDIRECT, |a| a.home)
        .unwrap()
}

async fn authorize_id(app: &axum::Router, cookie: &str) -> Value {
    let convert = |s: String| {
        s.replace("mcp%3Aread", "openid")
            .replace("%2Fmcp", "%2Fapi%2Fauth%2Foauth2%2Fuserinfo")
    };
    let url = convert(authorize()) + "&nonce=example";
    let page = send(app, &url, cookie, "", None).await;
    page.check(200);
    let key = page
        .2
        .split_once("name=\"approval\" value=\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let r = send(
        app,
        "/api/auth/oauth2/consent",
        cookie,
        "",
        Some(format!("approval={key}&accept=true")),
    )
    .await;
    r.check(303);
    let callback = auth_oauth_provider::Url::parse(r.1["location"].to_str().unwrap()).unwrap();
    let (_, code) = callback.query_pairs().find(|p| p.0 == "code").unwrap();
    let r = exchange(app, convert(form(&code))).await;
    r.check(200);
    r.value()
}

#[tokio::test]
async fn openid_subject_only() {
    assert!(service().openid_config().is_none());
    let svc = service_id();
    let doc = svc.openid_config().unwrap();
    let (_d, c, app) = fixture(svc, false).await;
    let path = "/api/auth/.well-known/openid-configuration";
    assert_eq!(send(&app, path, "", "", None).await.value(), doc);
    assert_eq!(doc["userinfo_endpoint"], format!("{}{INFO}", origin()));
    assert_eq!(doc["scopes_supported"], json!(["openid"]));
    let cookie = login(&app).await;
    let t = authorize_id(&app, &cookie).await;
    let raw = t["access_token"].as_str().unwrap();
    let id = t["id_token"].as_str().unwrap();
    let payload = B64.decode(id.split('.').nth(1).unwrap()).unwrap();
    let v: Value = serde_json::from_slice(&payload).unwrap();
    assert_eq!(v["aud"], CLIENT);
    assert_eq!(v["nonce"], "example");
    assert!(v["sub"].is_string());
    for data in [None, Some(String::new())] {
        let r = send(&app, INFO, "", raw, data).await;
        r.check(200);
        assert_eq!(r.value(), json!({"sub":v["sub"]}));
    }
    send(&app, INFO, "", id, None).await.check(401);
    send(&app, INFO, "", "", None).await.check(401);
    c.execute("DELETE FROM oauthConsent", ()).await.unwrap();
    send(&app, INFO, "", raw, None).await.check(401);
}
#[path = "logout.rs"]
mod logout;

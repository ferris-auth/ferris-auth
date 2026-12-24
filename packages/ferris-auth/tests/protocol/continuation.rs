use super::*;
#[path = "continuation_page.rs"]
mod consent_page;
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::hmac;
const PRE: &str = "/api/auth/oauth2/public-client-prelogin";
const NEXT: &str = "/api/auth/oauth2/continue";

fn fixture(seconds: i64) -> String {
    let url = authorize();
    let mut pairs: Vec<(String, String)> =
        serde_urlencoded::from_str(url.split_once('?').unwrap().1).unwrap();
    let t = chrono::Utc::now().timestamp_millis();
    pairs.push(("ba_iat".into(), t.to_string()));
    pairs.push(("exp".into(), (t / 1000 + seconds).to_string()));
    let mut fields: Vec<_> = pairs.iter().map(|v| v.0.clone()).collect();
    fields.push("ba_param".into());
    pairs.extend(fields.into_iter().map(|k| ("ba_param".into(), k)));
    pairs.sort();
    let data = serde_urlencoded::to_string(&pairs).unwrap();
    let signature = hmac::sign(
        &hmac::Key::new(hmac::HMAC_SHA256, &[42; 32]),
        data.as_bytes(),
    );
    pairs.push(("sig".into(), STANDARD.encode(signature)));
    serde_urlencoded::to_string(pairs).unwrap()
}

#[tokio::test]
async fn signed_continuation_requires_fresh_approval() {
    let svc = service().signed_queries(&[42; 32]).unwrap();
    let (_d, _, app) = with_service(svc).await;
    let query = std::env::var("NATIVE_QUERY_FILE")
        .map(|p| std::fs::read_to_string(p).unwrap())
        .unwrap_or_else(|_| fixture(300));
    let post = async |path: &str, cookie: &str, data: serde_json::Value, status| {
        let r = send(&app, path, cookie, "", Some(data.to_string())).await;
        r.check(status);
        r
    };
    let pre = |q: &str| json!({"client_id":CLIENT,"oauth_query":q});
    let p = post(PRE, "", pre(&query), 200).await;
    assert_eq!(p.value(), json!({"client_id":CLIENT,"redirect_uris":[]}));
    post(PRE, "", pre(&fixture(-1)), 400).await;
    post(PRE, "", pre(&query.replace("fixture-client", "other")), 400).await;
    post(
        PRE,
        "",
        json!({"client_id":"other","oauth_query":query}),
        401,
    )
    .await;
    let cookie = login(&app).await;
    post(NEXT, &cookie, json!({"oauth_query":query}), 400).await;
    for flag in ["selected", "created", "postLogin"] {
        let r = post(NEXT, &cookie, json!({"oauth_query":query,(flag):true}), 200).await;
        let v = r.value();
        assert_eq!(v["redirect"], true);
        let url = v["url"].as_str().unwrap().strip_prefix(&origin()).unwrap();
        assert!(url.starts_with("/api/auth/oauth2/authorize?"));
        let page = send(&app, url, &cookie, "", None).await;
        page.check(200);
        assert!(page.2.contains("name=\"approval\""));
    }
}

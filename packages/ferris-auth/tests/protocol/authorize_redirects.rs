use super::*;

const LOGIN: &str = "/login";
const CONSENT: &str = "/identity/consent";
const PRELOGIN: &str = "/api/auth/oauth2/public-client-prelogin";

#[tokio::test]
async fn standalone_authorization_get_redirects_with_signed_query() {
    let svc = service()
        .signed_queries(&[42; 32])
        .unwrap()
        .authorization_redirects(LOGIN, CONSENT)
        .unwrap();
    let (_dir, conn, app) = with_service(svc).await;
    let cookie = login(&app).await;
    let url = authorize();
    let expected: Vec<(String, String)> =
        serde_urlencoded::from_str(url.split_once('?').unwrap().1).unwrap();
    for (session, page) in [("", LOGIN), (cookie.as_str(), CONSENT)] {
        let reply = send(&app, &url, session, "", None).await;
        reply.check(302);
        assert!(reply.2.is_empty());
        assert!(!reply.1.contains_key("set-cookie"));
        let (path, query) = reply.1["location"]
            .to_str()
            .unwrap()
            .split_once('?')
            .unwrap();
        assert_eq!(path, page);
        let pairs: Vec<(String, String)> = serde_urlencoded::from_str(query).unwrap();
        for parameter in &expected {
            assert!(pairs.contains(parameter), "missing {}", parameter.0);
        }
        assert!(pairs.iter().all(|(name, _)| name != "code"));
        let input = |q: &str| Some(json!({"client_id":CLIENT,"oauth_query":q}).to_string());
        send(&app, PRELOGIN, "", "", input(query)).await.check(200);
        let changed = query.replace("state=fixture", "state=changed");
        send(&app, PRELOGIN, "", "", input(&changed))
            .await
            .check(400);
    }
    for invalid in [url.replace("S256", "plain"), url.replace(CLIENT, "unknown")] {
        let reply = send(&app, &invalid, &cookie, "", None).await;
        reply.check(400);
        assert!(!reply.1.contains_key("location"));
    }
    for sql in [
        "SELECT COUNT(*) FROM oauthConsent",
        "SELECT COUNT(*) FROM verification WHERE identifier LIKE 'approval:%'",
    ] {
        let mut rows = conn.query(sql, ()).await.unwrap();
        assert_eq!(
            rows.next().await.unwrap().unwrap().get::<i64>(0).unwrap(),
            0
        );
    }
}

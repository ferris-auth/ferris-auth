use super::*;
use std::sync::Arc;

const PAGE: &str = "/identity/consent";

#[test]
fn continuation_page_is_one_same_origin_path() {
    for path in [
        "https://other.example.test/consent",
        "//other.example.test/consent",
        "/identity/../consent",
        "/identity/%2fconsent",
        "/identity\\consent",
        "/consent?x=1",
        "/consent#x",
    ] {
        assert!(bare().continuation_consent_page(path).is_err(), "{path}");
    }
    let svc = bare().continuation_consent_page(PAGE).unwrap();
    assert!(svc.continuation_consent_page(PAGE).is_err());
}

#[tokio::test]
async fn continuation_page_requires_signed_queries() {
    let db = Arc::new(
        libsql::Builder::new_local(":memory:")
            .build()
            .await
            .unwrap(),
    );
    let svc = bare().continuation_consent_page(PAGE).unwrap();
    assert!(
        builder(svc)
            .build_native_sqlite(db, config())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn continuation_page_returns_signed_query_without_issuing_consent() {
    let svc = service()
        .signed_queries(&[42; 32])
        .unwrap()
        .continuation_consent_page(PAGE)
        .unwrap();
    let (_dir, conn, app) = with_service(svc).await;
    let cookie = login(&app).await;
    let query = super::fixture(300);
    for flag in ["selected", "created", "postLogin"] {
        let body = json!({"oauth_query":query,(flag):true}).to_string();
        let reply = send(&app, NEXT, &cookie, "", Some(body.clone())).await;
        reply.check(200);
        assert_eq!(
            reply.value(),
            json!({"redirect":true,"url":format!("{PAGE}?{query}")})
        );
        assert!(!reply.1.contains_key("set-cookie"));
        send(&app, NEXT, "unrelated=1", "", Some(body))
            .await
            .check(401);
    }
    let denied =
        json!({"selected":true,"oauth_query":query.replace("state=fixture", "state=tampered")});
    send(&app, NEXT, &cookie, "", Some(denied.to_string()))
        .await
        .check(400);
    let mut rows = conn
        .query("SELECT COUNT(*) FROM oauthConsent", ())
        .await
        .unwrap();
    assert_eq!(
        rows.next().await.unwrap().unwrap().get::<i64>(0).unwrap(),
        0
    );
}

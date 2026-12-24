use super::*;
use ferris_auth::provider::ConfidentialAction::*;
const INSPECT: &str = "/api/auth/oauth2/introspect";
const ROTATE: &str = "/api/auth/oauth2/client/rotate-secret";

#[tokio::test]
async fn confidential_isolation() {
    assert!(
        service()
            .oauth_server_config()
            .unwrap()
            .get("introspection_endpoint")
            .is_none()
    );
    let svc = service().confidential_clients(|action, key, _| {
        key == "observer"
            && match action {
                RotateSecret(a) => a.role == "owner",
                Introspect => true,
                RotateKeys => false,
            }
    });
    let (_d, c, app) = with_service(svc.clone()).await;
    let cookie = login(&app).await;
    let token = issue(&app, &cookie).await;
    c.execute("INSERT INTO oauthClient(id,clientId,redirectUris,tokenEndpointAuthMethod,clientSecret,disabled,referenceId)
        SELECT ?,'observer','[]','client_secret_post','unusable',0,id FROM organization",
        [uuid::Uuid::now_v7().to_string()]).await.unwrap();
    let data = || Some(json!({"client_id":"observer"}).to_string());
    send(&app, INSPECT, "", "", Some("token=x".into()))
        .await
        .check(401);
    send(&app, ROTATE, "", "", data()).await.check(400);
    let r = send(&app, ROTATE, &cookie, "", data()).await;
    r.check(200);
    let v = r.value();
    let secret = v["client_secret"].as_str().unwrap();
    let form =
        |pwd: &str, t: &str| Some(format!("token={t}&client_id=observer&client_secret={pwd}"));
    let inspect = |pwd: &str, t: &str| send(&app, INSPECT, "", "", form(pwd, t));
    let inactive = json!({"active":false});
    assert_eq!(inspect(secret, &token).await.value(), inactive);
    c.execute(
        "INSERT INTO oauthClientResource(id,clientId,resourceId,createdAt)
        SELECT ?,'observer',identifier,createdAt FROM oauthResource",
        [uuid::Uuid::now_v7().to_string()],
    )
    .await
    .unwrap();
    let active = inspect(secret, &token).await.value();
    assert_eq!(active["active"], true);
    assert_eq!(active["client_id"], CLIENT);
    assert!(active.get("binding").is_none());
    let session = send(&app, "/api/auth/token", &cookie, "", None)
        .await
        .value();
    let jwt = session["token"].as_str().unwrap();
    assert_eq!(inspect(secret, jwt).await.value(), inactive);
    call(&app, jwt, 401).await;
    assert!(svc.verify_session_token(&c, jwt).await.is_some());
    assert!(svc.verify_session_token(&c, &token).await.is_none());
    let v = send(&app, ROTATE, &cookie, "", data()).await.value();
    let next = v["client_secret"].as_str().unwrap();
    inspect(secret, &token).await.check(401);
    assert_eq!(inspect(next, &token).await.value()["active"], true);
    c.execute("DELETE FROM oauthConsent", ()).await.unwrap();
    assert_eq!(inspect(next, &token).await.value(), inactive);
    c.execute(
        "UPDATE oauthClient SET disabled=1 WHERE clientId='observer'",
        (),
    )
    .await
    .unwrap();
    inspect(next, &token).await.check(401);
    send(&app, ROTATE, &cookie, "", data()).await.check(400);
}

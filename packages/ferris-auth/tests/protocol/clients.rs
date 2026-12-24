use super::*;
use ferris_auth::provider::{ClientAction, ManagedClient};
use serde_json::Value;
const CREATE: &str = "/api/auth/oauth2/create-client";
const LIST: &str = "/api/auth/oauth2/get-clients";
const UPDATE: &str = "/api/auth/oauth2/update-client";
const DELETE: &str = "/api/auth/oauth2/delete-client";
fn input() -> Value {
    json!({"redirect_uris":[REDIRECT],"client_name":"Demo","scope":"mcp:read",
 "contacts":["owner@example.test"],"token_endpoint_auth_method":"none"})
}
#[tokio::test]
async fn client_directory() {
    let (_d, c, app) = with_service(service().client_privileges(|a, _, _, _| a.home)).await;
    let cookie = login(&app).await;
    let req = async |url: &str, body: Option<Value>, status| {
        let r = send(&app, url, &cookie, "", body.map(|b| b.to_string())).await;
        r.check(status);
        r
    };
    send(&app, LIST, "", "", None).await.check(401);
    for wrong in [
        json!({"redirect_uris":["http://example.test"]}),
        json!({"grant_types":["client_credentials"]}),
        json!({"scope":"admin"}),
        json!({"skip_consent":true}),
        json!({"disabled":false}),
        json!({"reference_id":"other"}),
    ] {
        let mut v = input();
        v.as_object_mut()
            .unwrap()
            .extend(wrong.as_object().unwrap().clone());
        req(CREATE, Some(v), 400).await;
    }
    assert_eq!(req(LIST, None, 200).await.value(), json!([]));
    let x = req(CREATE, Some(input()), 201).await.value();
    assert!(x.get("client_secret").is_none());
    assert_eq!(x["contacts"], input()["contacts"]);
    let k = x["client_id"].as_str().unwrap();
    assert_ne!(k, CLIENT);
    let get = format!("/api/auth/oauth2/get-client?client_id={k}");
    assert_eq!(req(&get, None, 200).await.value(), x);
    assert_eq!(req(LIST, None, 200).await.value(), json!([x]));
    req(&authorize().replace(CLIENT, k), None, 400).await;
    req(DELETE, Some(json!({"client_id":CLIENT})), 401).await;
    let edit = json!({"client_id":k,"update":{"client_name":"New"}});
    let v = req(UPDATE, Some(edit.clone()), 200).await.value();
    assert_eq!(v["client_name"], "New");
    assert_eq!(v["redirect_uris"], input()["redirect_uris"]);
    let del = json!({"client_id":k});
    let other = req(CREATE, Some(input()), 201).await.value();
    c.execute(
        "UPDATE oauthClient SET referenceId='other' WHERE clientId=?1",
        [k],
    )
    .await
    .unwrap();
    req(&get, None, 404).await;
    req(UPDATE, Some(edit), 404).await;
    req(DELETE, Some(del), 404).await;
    assert_eq!(req(LIST, None, 200).await.value(), json!([other]));
    req(DELETE, Some(json!({"client_id":other["client_id"]})), 200).await;
    assert_eq!(req(LIST, None, 200).await.value(), json!([]));
}
#[path = "client_admin.rs"]
mod server;

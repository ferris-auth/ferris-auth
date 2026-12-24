use super::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use ed25519_dalek::{SigningKey, pkcs8::EncodePrivateKey};
use ferris_auth::provider::ConfidentialAction;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde_json::Value;

const PATH: &str = "/api/auth/oauth2/client/rotate-keys";
fn pair() -> (EncodingKey, Value) {
    let mut seed = [0; 32];
    getrandom::fill(&mut seed).unwrap();
    let key = SigningKey::from_bytes(&seed);
    let x = B64.encode(key.verifying_key().to_bytes());
    let der = key.to_pkcs8_der().unwrap();
    (
        EncodingKey::from_ed_der(der.as_bytes()),
        json!({"keys":[{
            "kid":"current","kty":"OKP","alg":"EdDSA","crv":"Ed25519","x":x
        }]}),
    )
}

fn input(key: &EncodingKey, keys: &Value, jti: &str, path: &str) -> Option<String> {
    let mut h = Header::new(Algorithm::EdDSA);
    h.kid = Some("current".into());
    let t = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
    let v = json!({"iss":"pair","aud":format!("{}{path}",origin()),"sub":"pair",
        "iat":t,"exp":t+60,"jti":jti});
    Some(
        json!({"client_assertion":jsonwebtoken::encode(&h,&v,key).unwrap(),
        "client_assertion_type":"urn:ietf:params:oauth:client-assertion-type:jwt-bearer",
        "jwks":keys})
        .to_string(),
    )
}

#[tokio::test]
async fn current_key_only() {
    let svc = service()
        .confidential_clients(|a, k, _| k == "pair" && matches!(a, ConfidentialAction::RotateKeys));
    let (_d, c, app) = with_service(svc).await;
    let (first, old) = pair();
    let (second, new) = pair();
    c.execute("INSERT INTO oauthClient(id,clientId,redirectUris,tokenEndpointAuthMethod,jwks,disabled,referenceId)
        SELECT ?,'pair','[]','private_key_jwt',?,0,id FROM organization",
        [uuid::Uuid::now_v7().to_string(),old.to_string()]).await.unwrap();
    let post = |b| send(&app, PATH, "", "", b);
    let mut bad = new.clone();
    bad["keys"][0]["d"] = json!("invalid");
    post(input(&first, &bad, "one", PATH)).await.check(400);
    post(input(&first, &new, "one", "/api/auth"))
        .await
        .check(400);
    post(input(&second, &new, "one", PATH)).await.check(400);
    let r = post(input(&first, &new, "one", PATH)).await;
    r.check(200);
    assert_eq!(r.value(), json!({"client_id":"pair","jwks":new}));
    post(input(&first, &old, "two", PATH)).await.check(400);
    post(input(&second, &old, "one", PATH)).await.check(400);
    post(input(&second, &old, "two", PATH)).await.check(200);
}

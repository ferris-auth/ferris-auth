use super::*;
#[path = "machines/credentials.rs"]
mod credentials;
use ferris_auth::provider::MachineGrant;
use uuid::Uuid;
const A: &str = "https://alpha.example.test/tools";
const B: &str = "https://beta.example.test/tools";

fn id() -> String {
    Uuid::now_v7().to_string()
}

#[tokio::test]
async fn multiple_machine_grants() {
    let org = id();
    let mut svc = service().confidential_clients(|_, _, _| true);
    for (k, r) in [("a", A), ("b", B)] {
        svc = svc
            .machine_grant(MachineGrant {
                client: k.into(),
                organization: org.clone(),
                resource: r.into(),
                scopes: vec!["read".into(), "list".into()],
            })
            .unwrap();
    }
    let (_d, c, app) = with_service(svc).await;
    let secret = id();
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use sha2::{Digest, Sha256};
    let hash = URL_SAFE_NO_PAD.encode(Sha256::digest(secret.as_bytes()));
    for (k, r) in [("a", A), ("b", B)] {
        c.execute(r#"INSERT INTO oauthClient(id,clientId,redirectUris,tokenEndpointAuthMethod,clientSecret,disabled,referenceId,grantTypes,clientCredentialsScopes)
            VALUES(?,?,'[]','client_secret_post',?,0,?,'["client_credentials"]','["read","list"]')"#,[id(),k.into(),hash.clone(),org.clone()]).await.unwrap();
        c.execute(r#"INSERT INTO oauthResource(id,identifier,name,allowedScopes,disabled,signingAlgorithm,accessTokenTtl)
            VALUES(?,?,'fixture','["read","list"]',0,'EdDSA',300)"#,[id(),r.into()]).await.unwrap();
        c.execute(
            "INSERT INTO oauthClientResource(id,resourceId,clientId) VALUES(?,?,?)",
            [id(), r.into(), k.into()],
        )
        .await
        .unwrap();
    }
    let mint = |k: &str, r: &str, s: &str| {
        exchange(
            &app,
            format!(
                "grant_type=client_credentials&client_id={k}&client_secret={secret}&resource={r}&scope={s}"
            ),
        )
    };
    let inspect = |k: &str, t: &str| {
        send(
            &app,
            "/api/auth/oauth2/introspect",
            "",
            "",
            Some(format!("token={t}&client_id={k}&client_secret={secret}")),
        )
    };
    credentials::check(&app).await;
    for (k, r) in [("a", A), ("b", B)] {
        let v = mint(k, r, "read+list").await.value();
        assert_eq!(v["expires_in"], 300);
        assert_eq!(v["token_type"], "Bearer");
        assert!(v.get("refresh_token").is_none());
        assert!(v.get("id_token").is_none());
        let t = v["access_token"].as_str().unwrap();
        let doc = inspect(k, t).await.value();
        assert_eq!(doc["active"], true);
        assert_eq!(doc["scope"], "read list");
        assert_eq!(doc["sub"], k);
        assert_eq!(doc["aud"], r);
        assert_eq!(doc["exp"], v["expires_at"]);
        assert_eq!(
            doc["exp"].as_i64().unwrap() - doc["iat"].as_i64().unwrap(),
            300
        );
        assert!(doc.get("sid").is_none());
        call(&app, t, 401).await;
        if k == "a" {
            assert_eq!(inspect("b", t).await.value()["active"], false);
        }
        c.execute(
            "UPDATE oauthResource SET policyVersion=2 WHERE identifier=?",
            [r],
        )
        .await
        .unwrap();
        assert_eq!(inspect(k, t).await.value()["active"], false);
    }
    mint("a", B, "read").await.check(400);
    mint("a", A, "openid").await.check(400);
    mint("b", B, "read+write").await.check(400);
    c.execute("DELETE FROM oauthClientResource", ())
        .await
        .unwrap();
    mint("a", A, "read").await.check(400);
}

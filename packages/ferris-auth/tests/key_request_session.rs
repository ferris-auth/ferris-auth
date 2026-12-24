#[path = "key_request_session/fixture.rs"]
mod fixture;

use ferris_auth::{ApiKeyRequestSessions, adapters::Adapter};
use fixture::*;
use serde_json::json;
#[path = "key_request_session/boundary.rs"]
mod boundary;

#[tokio::test]
async fn standalone_user_key_request_session() {
    exercise(Adapter::default()).await;
}

#[cfg(feature = "sea-orm")]
#[tokio::test]
async fn sea_orm_user_key_request_session() {
    exercise(Adapter::SeaOrm(ferris_auth::adapters::SeaOrmAdapter)).await;
}

async fn exercise(adapter: Adapter) {
    let f = Fixture::new(adapter).await;
    let before = f.number("SELECT count(*) FROM session").await;
    f.exec("UPDATE apikey SET remaining=4").await;
    let raw = f.key["key"].as_str().unwrap();
    let headers = [("x-api-key", raw)];
    let request = |path| get(&f.enabled, path, &headers);
    let (status, set_cookie, body) = request("get-session").await;
    assert_eq!(status, 200);
    assert!(!set_cookie);
    let s = &body["session"];
    assert_eq!(s.as_object().unwrap().len(), 8);
    assert_eq!(s["id"], f.key["id"]);
    assert_eq!(s["userId"], body["user"]["id"]);
    assert_eq!(s["expiresAt"], f.key["expiresAt"]);
    assert!(s["token"].as_str() == Some(raw));
    assert!(s["ipAddress"].is_null());
    for name in ["createdAt", "updatedAt"] {
        assert!(chrono::DateTime::parse_from_rfc3339(s[name].as_str().unwrap()).is_ok());
    }
    assert_eq!(f.number("SELECT requestCount FROM apikey").await, 1);

    let caller = ("user-agent", "fixture client");
    let replay = get(
        &f.enabled,
        "get-session",
        &[("x-api-key", raw), caller, ("cookie", "theme=dark")],
    )
    .await;
    assert_eq!(replay.0, 200);
    assert!(!replay.1);
    assert_eq!(replay.2["session"]["userAgent"], "fixture client");
    assert!(replay.2["session"]["token"].as_str() == Some(raw));

    let listing = request("organization/list").await;
    assert_eq!(listing.0, 200);
    assert!(!listing.1);
    assert_eq!(listing.2.as_array().unwrap().len(), 1);
    assert_eq!(listing.2[0]["id"], json!(f.org));
    assert_eq!(f.number("SELECT requestCount FROM apikey").await, 3);

    boundary::assert_no_replay(&f, adapter, raw).await;
    assert_eq!(request("admin/list-users").await.0, 401);
    assert_eq!(f.number("SELECT requestCount FROM apikey").await, 3);
    assert_eq!(f.number("SELECT remaining FROM apikey").await, 1);
    assert_eq!(f.number("SELECT count(*) FROM session").await, before);

    let missing = ApiKeyRequestSessions {
        organization_id: uuid::Uuid::now_v7(),
        allow_organization_list: false,
    };
    let other = profile(adapter)
        .api_key_request_sessions(missing)
        .build(f.db.clone(), config())
        .await
        .unwrap();
    assert_eq!(
        get(&other, "get-session", &[("x-api-key", raw)]).await.0,
        401
    );

    f.exec("UPDATE apikey SET enabled=0").await;
    let denied = request("get-session").await;
    assert_eq!(denied.0, 401);
    assert_eq!(denied.2["code"], "KEY_DISABLED");
    assert_eq!(f.number("SELECT requestCount FROM apikey").await, 3);
    assert_eq!(f.number("SELECT count(*) FROM session").await, before);
}

#[tokio::test]
async fn managed_hosts_reject_the_standalone_option() {
    let adapter = Adapter::default();
    let f = Fixture::new(adapter).await;
    let builder = profile(adapter).api_key_request_sessions(ApiKeyRequestSessions {
        organization_id: f.org,
        allow_organization_list: true,
    });
    let managed = ferris_auth::HostIdentity {
        project_session: |user, session, _| json!({"user":user,"session":session}),
        normalize_username: None,
        honor_sign_in_options: false,
        legacy_passkey_routes: false,
    };
    let error = builder
        .managed_routes(f.db.clone(), config(), "fixture", managed)
        .await
        .err()
        .unwrap();
    assert_eq!(error.to_string(), "Invalid host-managed identity profile");
}

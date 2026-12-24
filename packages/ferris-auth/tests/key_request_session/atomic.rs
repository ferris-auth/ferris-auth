use super::*;
use auth_api_key::ApiError;
use ferris_auth::plugins::KeyPolicy;

#[tokio::test]
async fn failed_key_projection_rolls_back_usage_and_expiry_removes_the_key() {
    exercise(Adapter::default()).await;
    #[cfg(feature = "sea-orm")]
    exercise(Adapter::SeaOrm(ferris_auth::adapters::SeaOrmAdapter)).await;
}

async fn exercise(adapter: Adapter) {
    let f = Fixture::new(adapter).await;
    f.exec("UPDATE apikey SET remaining=4").await;
    let policy = KeyPolicy {
        refill: true,
        ..KeyPolicy::default()
    };
    let raw = f.key["key"].as_str().unwrap();
    let db = f.db.connect().unwrap();
    let err = policy
        .with_verified_user_key(
            adapter.key_compiler(),
            &db,
            raw,
            &f.org.to_string(),
            async |_, outcome| {
                assert_eq!(outcome["key"]["referenceId"], f.key["referenceId"]);
                Err::<(), _>(ApiError { status: 503, code: "FIXTURE_FAILURE" })
            },
        )
        .await
        .unwrap_err();
    assert_eq!(err.code, "FIXTURE_FAILURE");
    assert_eq!(f.number("SELECT requestCount FROM apikey").await, 0);
    assert_eq!(f.number("SELECT remaining FROM apikey").await, 4);
    assert_eq!(f.number("SELECT count(*) FROM apikey WHERE lastRequest IS NULL").await, 1);

    let sessions = f.number("SELECT count(*) FROM session").await;
    f.exec("UPDATE apikey SET expiresAt=1").await;
    let headers = [("x-api-key", raw)];
    let expired = get(&f.enabled, "get-session", &headers).await;
    assert_eq!((expired.0, expired.1), (401, false));
    assert_eq!(expired.2["code"], "KEY_EXPIRED");
    assert_eq!(f.number("SELECT count(*) FROM apikey").await, 0);
    assert_eq!(f.number("SELECT count(*) FROM key_scope").await, 0);
    assert_eq!(f.number("SELECT count(*) FROM session").await, sessions);
}

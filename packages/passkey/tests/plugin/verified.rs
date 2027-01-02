use super::*;
use std::sync::Arc;

#[tokio::test]
async fn confirmation_must_match_the_write_transaction() {
    let fixture = Arc::new(host::Fixture {
        web: ferris_auth_passkey::relying_party(ORIGIN).unwrap(),
        data: Default::default(),
    });
    let app = ferris_auth_passkey::routes::<host::Fixture>(true).with_state(fixture.clone());
    let register = json!({"password":"fixture"});
    let revoke = json!({"password":"fixture","id":host::USER});
    for session in ["changed-session", "changed-owner"] {
        send(&app, "register", session, register.clone(), 401).await;
        send(&app, "revoke", session, revoke.clone(), 401).await;
    }
    send(&app, "register", "first", register, 200).await;
    send(&app, "revoke", "first", revoke, 400).await;
    assert_eq!(
        fixture.data.lock().unwrap().outcomes,
        [false, false, false, false, true, false]
    );
}

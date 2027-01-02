use super::*;
use webauthn_authenticator_rs::{prelude::*, softpasskey::SoftPasskey};

#[tokio::test]
async fn software_authenticator_round_trip_and_replay() {
    exercise(false).await;
}
#[tokio::test]
async fn native_profile() {
    exercise(true).await;
}
async fn exercise(native: bool) {
    let (_dir, app, db, cookie) = if native {
        native::setup().await
    } else {
        setup().await
    };
    let origin = Url::parse(ORIGIN).unwrap();
    let mut key = register(&app, &cookie).await;
    let finish = "/passkey/finish";
    let res = post(&app, "", "/passkey/login", json!({"username":"fixture"})).await;
    assert_eq!(res.status(), 200);
    let start = body(res).await;
    assert_eq!(start["options"]["userVerification"], "required");
    let opts = json!({"publicKey":start["options"]});
    let assertion = key
        .do_authentication(origin.clone(), serde_json::from_value(opts).unwrap())
        .unwrap();
    let data = json!({"handle":start["handle"],"credential":assertion});
    let response = post(&app, "", finish, data.clone()).await;
    assert_eq!(response.status(), 200);
    assert!(response.headers().contains_key("set-cookie"));
    assert_eq!(post(&app, "", finish, data).await.status(), 401);
    let start = post(&app, "", "/passkey/login", json!({"username":"fixture"})).await;
    let pending = body(start).await;
    let opts = json!({"publicKey":pending["options"]});
    let assertion = key
        .do_authentication(origin, serde_json::from_value(opts).unwrap())
        .unwrap();
    db.execute("UPDATE user SET banned=1", ()).await.unwrap();
    let data = json!({"handle":pending["handle"],"credential":assertion});
    assert_eq!(post(&app, "", finish, data).await.status(), 401);
    assert_eq!(
        post(&app, "", "/passkey/login", json!({"username":"fixture"}))
            .await
            .status(),
        401
    );
}

#[tokio::test]
async fn revoke_registered_passkey() {
    let (_dir, app, _db, cookie) = setup().await;
    register(&app, &cookie).await;
    let list = get(&app, &cookie, "/passkey").await;
    let revoke = json!({"id":list[0]["id"],"password":PASSWORD});
    assert_eq!(
        post(&app, &cookie, "/passkey/revoke", revoke)
            .await
            .status(),
        204
    );
    assert_eq!(
        post(&app, "", "/passkey/login", json!({"username":"fixture"}))
            .await
            .status(),
        401
    );
}

pub(super) async fn register(app: &Router, cookie: &str) -> SoftPasskey {
    let origin = Url::parse(ORIGIN).unwrap();
    let res = post(
        app,
        cookie,
        "/passkey/register",
        json!({"password":PASSWORD}),
    )
    .await;
    assert_eq!(res.status(), 200);
    let start = body(res).await;
    assert_eq!(
        start["options"]["authenticatorSelection"]["userVerification"],
        "required"
    );
    let opts = json!({"publicKey":start["options"]});
    let mut key = SoftPasskey::new(true);
    let registration = key
        .do_registration(origin.clone(), serde_json::from_value(opts).unwrap())
        .unwrap();
    let data = json!({"handle":start["handle"],"credential":registration});
    let finish = "/passkey/finish";
    assert_eq!(post(app, cookie, finish, data.clone()).await.status(), 204);
    assert_eq!(post(app, cookie, finish, data).await.status(), 401);
    key
}

mod browser;
mod confirmed;

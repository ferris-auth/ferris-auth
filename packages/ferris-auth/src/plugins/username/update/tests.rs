use super::*;
use crate::auth::tests::{body, request};
use crate::plugins::*;
use axum::http::Method;
mod display;
mod fixture;
mod immutable;

#[tokio::test]
async fn standalone_username_self_update_respects_order_and_identity() {
    const PATH: &str = "/api/auth/update-user";
    let (_folder, conn, app, other, cookie) = fixture::setup().await;
    let with_order = |validation_order| {
        app.clone().layer(Extension(UsernameWriteOptions {
            normalize: |value| value.trim().to_ascii_lowercase(),
            validation_order,
        }))
    };
    let original =
        body(request(&app, Method::GET, "/api/auth/get-session", &cookie, None).await).await;
    let before = with_order(UsernameValidationOrder::BeforeNormalization);
    let after = with_order(UsernameValidationOrder::AfterNormalization);
    for (router, actor, payload, status, expected) in [
        (&app, "", json!({"username":"nope"}), 401, None),
        (
            &before,
            cookie.as_str(),
            json!({"username":" CHIEF "}),
            400,
            Some("INVALID_USERNAME"),
        ),
        (
            &after,
            cookie.as_str(),
            json!({"username":" ! "}),
            400,
            Some("USERNAME_TOO_SHORT"),
        ),
        (
            &after,
            cookie.as_str(),
            json!({"username":" OTHER "}),
            400,
            Some("USERNAME_IS_ALREADY_TAKEN"),
        ),
        (
            &after,
            cookie.as_str(),
            json!({"username":" CHIEF "}),
            200,
            None,
        ),
        (
            &after,
            cookie.as_str(),
            json!({"username":" New.Name "}),
            200,
            None,
        ),
        (
            &after,
            cookie.as_str(),
            json!({"displayUsername":"Mixed Case"}),
            200,
            None,
        ),
        (
            &after,
            cookie.as_str(),
            json!({"username":"victim","userId":other}),
            400,
            Some("VALIDATION_ERROR"),
        ),
        (
            &after,
            cookie.as_str(),
            json!({"displayUsername":"bad","activeOrganizationId":other}),
            400,
            Some("VALIDATION_ERROR"),
        ),
    ] {
        let rename = payload["username"] == " New.Name ";
        let reply = request(router, Method::POST, PATH, actor, Some(payload)).await;
        assert_eq!(reply.status(), status);
        assert!(!reply.headers().contains_key("set-cookie"));
        if let Some(code) = expected {
            assert_eq!(body(reply).await["code"], code);
        } else if status == 200 {
            assert_eq!(body(reply).await, json!({"status":true}));
            if rename {
                let session =
                    request(router, Method::GET, "/api/auth/get-session", actor, None).await;
                let session = body(session).await;
                assert_eq!(
                    session["user"]["displayUsername"],
                    original["user"]["displayUsername"]
                );
            }
        }
    }
    let session = request(&after, Method::GET, "/api/auth/get-session", &cookie, None).await;
    let session = body(session).await;
    assert_eq!(session["user"]["username"], "new.name");
    assert_eq!(session["user"]["displayUsername"], "Mixed Case");
    assert_eq!(session["user"]["role"], "superadmin");
    for key in ["id", "userId", "activeOrganizationId"] {
        assert_eq!(session["session"][key], original["session"][key]);
    }
    let mut rows = conn
        .query("SELECT username FROM user WHERE id=?", [other.as_str()])
        .await
        .unwrap();
    assert_eq!(
        rows.next()
            .await
            .unwrap()
            .unwrap()
            .get::<String>(0)
            .unwrap(),
        "other"
    );
}

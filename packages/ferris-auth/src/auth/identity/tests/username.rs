use super::*;
const CHECK: &str = "/is-username-available";

#[tokio::test]
async fn username_contract() {
    let (_d, app, _db, _) = setup().await;
    for (name, expected) in [("FiXTure", false), ("_a.5", true)] {
        let r = post(&app, "", CHECK, json!({"username":name})).await;
        assert_eq!(r.status(), 200);
        assert_eq!(body(r).await, json!({"available":expected}));
    }
    for path in [LOGIN, CHECK] {
        for (name, code) in [
            ("ab", "USERNAME_TOO_SHORT"),
            (" fixture", "INVALID_USERNAME"),
            ("abcdefghijklmnopqrstuvwxyz12345", "USERNAME_TOO_LONG"),
        ] {
            let r = post(&app, "", path, json!({"username":name,"password":PASSWORD})).await;
            assert_eq!(r.status(), 422);
            assert_eq!(body(r).await["code"], code);
        }
        let r = post(&app, "", path, json!({"username":4})).await;
        assert_eq!(r.status(), 400);
        assert_eq!(body(r).await["code"], "VALIDATION_ERROR");
    }
    let mut input = json!({"username":"Fixture","password":PASSWORD,"rememberMe":false});
    for url in [
        "//other.test",
        "https://other.test",
        "/\\other.test",
        "https://console.example.test.evil.test",
    ] {
        input["callbackURL"] = json!(url);
        let r = post(&app, "", LOGIN, input.clone()).await;
        assert_eq!(r.status(), 403);
        assert!(!r.headers().contains_key("set-cookie"));
    }
    input["callbackURL"] = json!("/account");
    let r = post(&app, "", LOGIN, input).await;
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["location"], "/account");
    assert!(!r.headers()["set-cookie"].to_str().unwrap().contains("Max-Age"));
    let data = body(r).await;
    assert_eq!(data["redirect"], true);
    assert_eq!(data["url"], "/account");
    assert!(data.get("token").is_none());
}

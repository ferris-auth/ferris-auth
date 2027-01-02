use super::*;
const CREATE: &str = "/passkey/generate-register-options";
const GET: &str = "/passkey/generate-authenticate-options";
const REGISTER: &str = "/passkey/verify-registration";
const AUTH: &str = "/passkey/verify-authentication";
mod rejection;
mod success;

fn cookie_pair(r: &Response) -> String {
    r.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string()
}
async fn options(app: &Router, path: &str, cookie: &str) -> (Value, String) {
    let r = request(app, Method::GET, path, cookie, None).await;
    assert_eq!(r.status(), 200, "{path}");
    assert!(r.headers()["set-cookie"].is_sensitive());
    let challenge = cookie_pair(&r);
    let attrs = r.headers()["set-cookie"].to_str().unwrap();
    for flag in [
        "HttpOnly",
        "Secure",
        "SameSite=Strict",
        "Path=/",
        "Max-Age=120",
    ] {
        assert!(attrs.contains(flag));
    }
    let out = body(r).await;
    assert!(out.get("handle").is_none());
    assert_eq!(out["timeout"], 60000);
    assert!(
        URL_SAFE_NO_PAD
            .decode(out["challenge"].as_str().unwrap())
            .is_ok()
    );
    (out, format!("{cookie}; {challenge}"))
}

async fn create(app: &Router, cookie: &str, key: &mut SoftPasskey) -> (Value, String, Value) {
    let path = format!("{CREATE}?authenticatorAttachment=cross-platform&name=My%20key&context=abc");
    let (out, token) = options(app, &path, cookie).await;
    let selection = &out["authenticatorSelection"];
    assert_eq!(selection["residentKey"], "preferred");
    assert_eq!(selection["userVerification"], "required");
    assert_eq!(selection["authenticatorAttachment"], "cross-platform");
    assert_eq!(out["user"]["name"], "My key");
    assert_eq!(out["user"]["displayName"], "test@example.test");
    let proof = wire::register(key, &out);
    (proof, token, out["user"]["id"].clone())
}

// SoftPasskey does not store resident keys. Emulate only credential selection
// and the returned handle. The software authenticator signs the real challenge.
async fn assertion(
    app: &Router,
    key: &mut SoftPasskey,
    credential: &Value,
    handle: &Value,
) -> (Value, String) {
    let (mut out, token) = options(app, GET, "").await;
    assert_eq!(out["userVerification"], "required");
    assert!(out.get("allowCredentials").is_none());
    out["allowCredentials"] = json!([{"id":credential,"type":"public-key"}]);
    (wire::authenticate(key, &out, handle), token)
}
mod atomic;
mod upstream;
mod wire;

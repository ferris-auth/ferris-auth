use super::*;
use crate::plugins::{TwoFactorOptions, generate_totp};
use axum::{Extension, http::header};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
mod delivery;
mod disable;
mod login;
mod pending;
mod recovery;
mod responses;

const SEND: &str = "/two-factor/send-otp";
const VERIFY: &str = "/two-factor/verify-otp";
const DISABLE: &str = "/two-factor/disable";
const BACKUP: &str = "/two-factor/verify-backup-code";
fn password() -> Value {
    json!({"password":PASSWORD})
}

fn delivery(app: Router) -> (Router, UnboundedReceiver<(String, Zeroizing<String>)>) {
    let (tx, rx) = unbounded_channel();
    let options = TwoFactorOptions::default()
        .with_encrypted_backup_codes()
        .with_otp(&[3; 32], move |user, code| {
            let ok = tx.send((user, code)).is_ok();
            async move {
                if ok {
                    Ok(())
                } else {
                    Err(io::Error::other("offline"))
                }
            }
        })
        .unwrap();
    (app.layer(Extension(options)), rx)
}

async fn enable(app: &Router, c: &str) -> Value {
    let result = post(app, c, "/two-factor/enable", password()).await;
    assert_eq!(result.status(), 200);
    let data = body(result).await;
    let url = Url::parse(data["totpURI"].as_str().unwrap()).unwrap();
    let field = url.query_pairs().find(|(k, _)| k == "secret").unwrap().1;
    let seed = totp_rs::Secret::try_from_base32(field.into_owned()).unwrap();
    let code = generate_totp(seed.as_bytes()).unwrap();
    let r = post(app, c, "/two-factor/verify-totp", json!({"code":code})).await;
    assert_eq!(r.status(), 200);
    data["backupCodes"].clone()
}

fn cookie(r: &Response) -> String {
    r.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

async fn another(app: &Router, codes: &Value) -> String {
    let data = json!({"username":"fixture","password":PASSWORD,"code":codes[0]});
    let r = post(app, "", LOGIN, data).await;
    assert_eq!(r.status(), 200);
    cookie(&r)
}
async fn expect(r: Response, status: u16, code: &str) {
    assert_eq!(r.status(), status);
    assert_eq!(body(r).await["code"], code);
}
async fn issue(
    app: &Router,
    c: &str,
    rx: &mut UnboundedReceiver<(String, Zeroizing<String>)>,
) -> Zeroizing<String> {
    let input = json!({"userId":"ignored","email":"wrong@example.invalid","trustDevice":false});
    let r = post(app, c, SEND, input).await;
    assert_eq!(r.status(), 200);
    assert_eq!(body(r).await, json!({"status":true}));
    let (owner, code) = rx.try_recv().unwrap();
    assert_eq!(get(app, c, "/get-session").await["user"]["id"], owner);
    assert!(code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit()));
    code
}
async fn redeem(app: &Router, c: &str, code: &str) -> Response {
    post(app, c, VERIFY, json!({"code":code})).await
}

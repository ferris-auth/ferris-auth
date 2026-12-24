use super::*;
use webauthn_authenticator_rs::{prelude::*, softpasskey::SoftPasskey};
pub(super) async fn check(app: &Router, c: &str) -> String {
    let origin = webauthn_rs::prelude::Url::parse(ORIGIN).unwrap();
    let mut key = SoftPasskey::new(true);
    let password = json!({"password":PASSWORD});
    let (start, _) = send(app, c, "passkey/register", password.clone(), 200).await;
    let options = json!({"publicKey":start["options"]});
    let reg = key
        .do_registration(origin.clone(), serde_json::from_value(options).unwrap())
        .unwrap();
    let finish = "passkey/finish";
    send(
        app,
        c,
        finish,
        json!({"handle":start["handle"],"credential":reg}),
        204,
    )
    .await;
    let (challenge, _) = send(app, "", "passkey/login", json!({"username":"fixture"}), 200).await;
    let options = json!({"publicKey":challenge["options"]});
    let signature = key
        .do_authentication(origin, serde_json::from_value(options).unwrap())
        .unwrap();
    let proof = json!({"handle":challenge["handle"],"credential":signature});
    let (_, issued) = send(app, "", finish, proof.clone(), 200).await;
    assert!(!issued.is_empty());
    send(app, "", finish, proof, 401).await;
    let list = "passkey/list-user-passkeys";
    let (keys, _) = send(app, c, list, Value::Null, 200).await;
    assert_eq!(keys.as_array().unwrap().len(), 1);
    assert!(keys[0]["publicKey"].is_string());
    let input = json!({"id":keys[0]["id"],"name":"fixture key"});
    let (named, _) = send(app, c, "passkey/update-passkey", input.clone(), 200).await;
    assert_eq!(named["passkey"]["name"], "fixture key");
    assert_eq!(named["passkey"]["publicKey"], keys[0]["publicKey"]);
    send(app, c, "passkey/delete-passkey", input, 200).await;
    assert_eq!(send(app, c, list, Value::Null, 200).await.0, json!([]));
    send(app, "", "passkey/login", json!({"username":"fixture"}), 401).await;
    let (enroll, _) = send(app, c, "two-factor/setup", password, 200).await;
    let secret = totp_rs::Secret::try_from_base32(enroll["secret"].as_str().unwrap()).unwrap();
    let code = totp_rs::Builder::new()
        .with_secret(secret)
        .build()
        .unwrap()
        .generate_current()
        .to_string();
    send(app, c, "two-factor/confirm", json!({"code":code}), 204).await;
    let path = "sign-in/username";
    let login = |code: &str| json!({"username":"fixture","password":PASSWORD,"code":code});
    send(app, "", path, login(""), 401).await;
    send(app, "", path, login(&code), 401).await;
    let (_, _) = send(
        app,
        c,
        "two-factor/get-totp-uri",
        json!({"password":PASSWORD}),
        200,
    )
    .await;
    let (updated, _) = send(
        app,
        c,
        "two-factor/generate-backup-codes",
        json!({"password":PASSWORD}),
        200,
    )
    .await;
    assert_eq!(updated["status"], true);
    let old = enroll["backupCodes"][0].as_str().unwrap();
    send(app, "", path, login(old), 401).await;
    let recovery = updated["backupCodes"][0].as_str().unwrap();
    let (_, recovered) = send(app, "", path, login(recovery), 200).await;
    send(app, "", path, login(recovery), 401).await;
    recovered
}

use super::*;

const ENABLE: &str = "/two-factor/enable";
const URI: &str = "/two-factor/get-totp-uri";
const ROTATE: &str = "/two-factor/generate-backup-codes";
const TOTP: &str = "/two-factor/verify-totp";

async fn check(r: Response, status: u16, code: &str, msg: &str) {
    assert_eq!(r.status(), status);
    assert!(!r.headers().contains_key(header::SET_COOKIE));
    assert_eq!(body(r).await, json!({"code":code,"message":msg}));
}

#[tokio::test]
async fn authorization_validation_and_proof_errors() {
    let (_dir, app, _, c) = native::setup().await;
    let send = |path, data| post(&app, &c, path, data);
    let invalid = || json!({"code":"invalid"});
    let wrong = || json!({"password":"wrong"});
    for path in [ENABLE, DISABLE, ROTATE, URI] {
        check(
            post(&app, "", path, password()).await,
            401,
            "UNAUTHORIZED",
            "Unauthorized",
        )
        .await;
        check(
            send(path, json!({})).await,
            400,
            "VALIDATION_ERROR",
            "[body.password] Invalid input: expected string, received undefined",
        )
        .await;
    }
    for path in [TOTP, BACKUP, VERIFY] {
        check(
            post(&app, "", path, invalid()).await,
            401,
            "INVALID_TWO_FACTOR_COOKIE",
            "Invalid two factor cookie",
        )
        .await;
        check(
            send(path, json!({})).await,
            400,
            "VALIDATION_ERROR",
            "[body.code] Invalid input: expected string, received undefined",
        )
        .await;
    }
    check(
        send(BACKUP, json!({"code":"invalid","disableSession":"yes"})).await,
        400,
        "VALIDATION_ERROR",
        "[body.disableSession] Invalid input: expected boolean, received string",
    )
    .await;
    check(
        send(TOTP, json!({"code":"invalid","trustDevice":1})).await,
        400,
        "VALIDATION_ERROR",
        "[body.trustDevice] Invalid input: expected boolean, received number",
    )
    .await;
    check(
        send(URI, password()).await,
        400,
        "TOTP_NOT_ENABLED",
        "TOTP not enabled",
    )
    .await;
    check(
        send(TOTP, invalid()).await,
        400,
        "TOTP_NOT_ENABLED",
        "TOTP not enabled",
    )
    .await;
    check(
        send(ROTATE, password()).await,
        400,
        "TWO_FACTOR_NOT_ENABLED",
        "Two factor isn't enabled",
    )
    .await;
    check(
        send(BACKUP, invalid()).await,
        400,
        "BACKUP_CODES_NOT_ENABLED",
        "Backup codes aren't enabled",
    )
    .await;
    check(
        send(ENABLE, json!({"password":PASSWORD,"method":"otp"})).await,
        400,
        "OTP_NOT_CONFIGURED",
        "OTP is not available",
    )
    .await;
    check(
        send(ENABLE, wrong()).await,
        400,
        "INVALID_PASSWORD",
        "Invalid password",
    )
    .await;
    let codes = enable(&app, &c).await;
    check(
        send(ENABLE, password()).await,
        400,
        "TOTP_ALREADY_ENABLED",
        "TOTP is already enabled",
    )
    .await;
    for path in [URI, ROTATE, DISABLE] {
        check(
            send(path, wrong()).await,
            400,
            "INVALID_PASSWORD",
            "Invalid password",
        )
        .await;
    }
    check(
        send(TOTP, invalid()).await,
        401,
        "INVALID_CODE",
        "Invalid code",
    )
    .await;
    let request = || json!({"code":codes[0],"disableSession":true});
    let ok = send(BACKUP, request()).await;
    assert_eq!(ok.status(), 200);
    assert!(!ok.headers().contains_key(header::SET_COOKIE));
    let user = get(&app, &c, "/get-session").await["user"].clone();
    assert_eq!(body(ok).await, json!({"user":user}));
    check(
        send(BACKUP, request()).await,
        401,
        "INVALID_BACKUP_CODE",
        "Invalid backup code",
    )
    .await;
}

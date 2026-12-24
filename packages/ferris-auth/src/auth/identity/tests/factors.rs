use super::*;
mod parity;

#[tokio::test]
async fn encrypted_enrollment_replay_recovery_and_ban() {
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
    let setup = "/two-factor/setup";
    let password = json!({"password":PASSWORD});
    assert_eq!(post(&app, "", setup, password.clone()).await.status(), 401);
    // Retry a pending enrollment in the same account before confirming.
    assert_eq!(
        post(&app, &cookie, setup, password.clone()).await.status(),
        200
    );
    let r = post(&app, &cookie, setup, password).await;
    assert_eq!(r.status(), 200);
    let enrollment = body(r).await;
    let seed = enrollment["secret"].as_str().unwrap();
    let uri = Url::parse(enrollment["totpURI"].as_str().unwrap()).unwrap();
    assert_eq!(uri.scheme(), "otpauth");
    assert_eq!(uri.host_str(), Some("totp"));
    assert!(
        uri.query_pairs()
            .any(|(k, v)| k == "issuer" && v == "Fixture Lab")
    );
    assert!(uri.query_pairs().any(|(k, v)| k == "secret" && v == seed));
    let recovery = enrollment["backupCodes"][0].as_str().unwrap();
    let otp = totp_rs::Builder::new()
        .with_secret(totp_rs::Secret::try_from_base32(seed).unwrap())
        .build()
        .unwrap();
    let code = otp.generate_current().to_string();
    let row = db
        .query("SELECT secret,backupCodes FROM twoFactor", ())
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    let sealed = if native {
        crate::native_sqlite::ciphertext(&row.get::<String>(0).unwrap()).unwrap()
    } else {
        row.get::<Vec<u8>>(0).unwrap()
    };
    assert!(!String::from_utf8_lossy(&sealed).contains(seed));
    assert!(!row.get::<String>(1).unwrap().contains(recovery));
    drop(row);
    for (token, status) in [(recovery, 401), (code.as_str(), 204)] {
        assert_eq!(
            post(&app, &cookie, "/two-factor/confirm", json!({"code":token}))
                .await
                .status(),
            status
        );
    }
    assert_eq!(
        get(&app, &cookie, "/get-session").await["user"]["twoFactorEnabled"],
        true
    );
    for (token, status) in [
        ("", 401),
        (code.as_str(), 401),
        (recovery, 200),
        (recovery, 401),
    ] {
        let data = json!({"username":"fixture","password":PASSWORD,"code":token});
        let result = post(&app, "", LOGIN, data).await;
        assert_eq!(result.status(), status);
        let hint = result.headers().get_all("set-cookie").iter().any(|value| {
            value
                .to_str()
                .unwrap()
                .contains("last_used_login_method=username;")
        });
        assert_eq!(hint, status == 200);
    }
    assert!(db.execute("INSERT INTO session (id,userId,token,expiresAt,createdAt,updatedAt,activeOrganizationId) SELECT ?,userId,?,9999999999999,1,1,organizationId FROM member",params![id(),id()]).await.is_err());
    db.execute("UPDATE user SET banned=1", ()).await.unwrap();
    assert!(get(&app, &cookie, "/get-session").await.is_null());
    let data =
        json!({"username":"fixture","password":PASSWORD,"code":enrollment["backupCodes"][1]});
    let blocked = post(&app, "", LOGIN, data).await;
    assert_eq!(blocked.status(), 403);
    assert_eq!(body(blocked).await["code"], "BANNED_USER");
}

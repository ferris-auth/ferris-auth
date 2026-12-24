use super::*;
use crate::plugins::generate_totp;

#[tokio::test]
async fn password_gated_seed_and_single_use_recovery() {
    let (_dir, app, db, cookie) = native::setup().await;
    let enable = "/two-factor/enable";
    let read = "/two-factor/get-totp-uri";
    let verify = "/two-factor/verify-totp";
    let rotate = "/two-factor/generate-backup-codes";
    let backup = "/two-factor/verify-backup-code";
    let pass = || json!({"password":PASSWORD});
    assert_eq!(post(&app, "", enable, pass()).await.status(), 401);
    assert_eq!(
        post(&app, &cookie, enable, json!({"password":PASSWORD,"issuer":"a:b"}))
            .await
            .status(),
        400
    );
    let result = post(&app, &cookie, enable, pass()).await;
    assert_eq!(result.status(), 200);
    let start = body(result).await;
    assert_eq!(start["method"], "totp");
    assert!(start.get("secret").is_none());
    let uri = Url::parse(start["totpURI"].as_str().unwrap()).unwrap();
    let field = |name: &str| uri.query_pairs().find(|(k, _)| k == name).unwrap().1.into_owned();
    assert_eq!(field("issuer"), "Fixture Lab");
    assert_eq!(field("period"), "30");
    assert_eq!(field("digits"), "6");
    let seed = totp_rs::Secret::try_from_base32(field("secret")).unwrap();
    assert_eq!(
        post(&app, &cookie, read, json!({"password":"wrong"}))
            .await
            .status(),
        401
    );
    let shown = body(post(&app, &cookie, read, pass()).await).await;
    assert!(shown["totpURI"] == start["totpURI"]);
    assert_eq!(post(&app, &cookie, rotate, pass()).await.status(), 400);
    let proof = json!({"code":generate_totp(seed.as_bytes()).unwrap()});
    db.execute("CREATE TRIGGER skip_activation BEFORE UPDATE OF verified ON twoFactor BEGIN SELECT RAISE(IGNORE); END",()).await.unwrap();
    assert_eq!(post(&app, &cookie, verify, proof.clone()).await.status(), 401);
    db.execute("DROP TRIGGER skip_activation", ()).await.unwrap();
    let accepted = post(&app, &cookie, verify, proof.clone()).await;
    assert_eq!(accepted.status(), 200);
    let data = body(accepted).await;
    assert_eq!(data["user"]["twoFactorEnabled"], true);
    assert!(data.get("token").is_none());
    assert_eq!(post(&app, &cookie, verify, proof).await.status(), 401);
    let denied = post(&app, &cookie, rotate, json!({"password":"wrong"})).await;
    assert_eq!(denied.status(), 401);
    let new = body(post(&app, &cookie, rotate, pass()).await).await;
    assert_eq!(new["status"], true);
    let stored = db
        .query("SELECT backupCodes,failedVerificationCount FROM twoFactor", ())
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.get::<i64>(1).unwrap(), 1);
    let first = &new["backupCodes"][0];
    assert!(!stored.get::<String>(0).unwrap().contains(first.as_str().unwrap()));
    drop(stored);
    for (code, status) in [(&start["backupCodes"][0], 401), (first, 200), (first, 401)] {
        let req = json!({"code":code});
        assert_eq!(post(&app, &cookie, verify, req.clone()).await.status(), 401);
        assert_eq!(post(&app, &cookie, backup, req).await.status(), status);
    }
    db.execute("UPDATE twoFactor SET lockedUntil=9999999999999", ())
        .await
        .unwrap();
    for path in [rotate, read] {
        assert_eq!(post(&app, &cookie, path, pass()).await.status(), 401);
    }
    assert!(generate_totp(&[]).is_err());
}

use super::*;

#[tokio::test]
async fn session_binding_expiry_attempt_budget_and_replay() {
    let (_dir, app, db, c) = native::setup().await;
    expect(
        post(&app, &c, SEND, json!({})).await,
        400,
        "OTP_NOT_CONFIGURED",
    )
    .await;
    let (app, mut rx) = delivery(app);
    for who in ["", &c] {
        expect(
            post(&app, who, SEND, json!({})).await,
            401,
            "INVALID_TWO_FACTOR_COOKIE",
        )
        .await;
    }
    assert!(rx.try_recv().is_err());
    let codes = enable(&app, &c).await;
    let other = another(&app, &codes).await;
    let code = issue(&app, &c, &mut rx).await;
    let proof = async |v: &str| redeem(&app, &c, v).await;
    let row = db
        .query("SELECT value,expiresAt-createdAt FROM verification", ())
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.get::<i64>(1).unwrap(), 180000);
    assert!(!row.get::<String>(0).unwrap().contains(code.as_str()));
    drop(row);
    expect(redeem(&app, &other, &code).await, 400, "OTP_HAS_EXPIRED").await;
    expect(
        redeem(&app, "", &code).await,
        401,
        "INVALID_TWO_FACTOR_COOKIE",
    )
    .await;
    let wrong = if code.as_str() == "000000" {
        "111111"
    } else {
        "000000"
    };
    expect(proof(wrong).await, 401, "INVALID_CODE").await;
    let ok = proof(&code).await;
    assert_eq!(ok.status(), 200);
    let data = body(ok).await;
    assert_eq!(data["user"]["twoFactorEnabled"], true);
    assert!(data.get("token").is_none());
    expect(proof(&code).await, 400, "OTP_HAS_EXPIRED").await;

    let code = issue(&app, &c, &mut rx).await;
    db.execute("UPDATE verification SET expiresAt=1", ())
        .await
        .unwrap();
    expect(proof(&code).await, 400, "OTP_HAS_EXPIRED").await;
    let code = issue(&app, &c, &mut rx).await;
    for _ in 0..5 {
        expect(proof("bad").await, 401, "INVALID_CODE").await;
    }
    expect(
        proof(&code).await,
        400,
        "TOO_MANY_ATTEMPTS_REQUEST_NEW_CODE",
    )
    .await;
    expect(proof(&code).await, 400, "OTP_HAS_EXPIRED").await;
    let old = issue(&app, &c, &mut rx).await;
    let code = issue(&app, &c, &mut rx).await;
    if old != code {
        expect(proof(&old).await, 401, "INVALID_CODE").await;
    }
    assert_eq!(proof(&code).await.status(), 200);
    let code = issue(&app, &c, &mut rx).await;
    db.execute("DELETE FROM member", ()).await.unwrap();
    expect(proof(&code).await, 401, "INVALID_TWO_FACTOR_COOKIE").await;
}

#[tokio::test]
async fn failed_delivery_never_arms_a_code() {
    let (_dir, app, _, c) = setup().await;
    enable(&app, &c).await;
    let (app, rx) = delivery(app);
    drop(rx);
    assert_eq!(post(&app, &c, SEND, json!({})).await.status(), 503);
    expect(redeem(&app, &c, "000000").await, 400, "OTP_HAS_EXPIRED").await;
}

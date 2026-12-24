use super::*;
use tokio::sync::Notify;

#[tokio::test]
async fn delivery_cannot_restore_superseded_or_revoked_challenges() {
    let (_dir, app, db, c) = setup().await;
    enable(&app, &c).await;
    let (tx, mut rx) = unbounded_channel();
    let resume = Arc::new(Notify::new());
    let wait = resume.clone();
    let options = TwoFactorOptions::default()
        .with_otp(&[3; 32], move |_, code| {
            tx.send(code).unwrap();
            let wait = wait.clone();
            async move {
                wait.notified().await;
                Ok(())
            }
        })
        .unwrap();
    let slow = app.clone().layer(Extension(options));
    let (app, mut mail) = delivery(app);
    let start = || {
        let (router, cookie) = (slow.clone(), c.clone());
        tokio::spawn(async move { post(&router, &cookie, SEND, json!({})).await })
    };
    let blocked = start();
    let old = tokio::time::timeout(std::time::Duration::from_secs(3), rx.recv())
        .await
        .unwrap()
        .unwrap();
    expect(redeem(&app, &c, &old).await, 400, "OTP_HAS_EXPIRED").await;
    let active = issue(&app, &c, &mut mail).await;
    resume.notify_one();
    assert_eq!(blocked.await.unwrap().status(), 401);
    assert_eq!(redeem(&app, &c, &active).await.status(), 200);

    let blocked = start();
    let code = tokio::time::timeout(std::time::Duration::from_secs(3), rx.recv())
        .await
        .unwrap()
        .unwrap();
    db.execute("DELETE FROM session", ()).await.unwrap();
    resume.notify_one();
    assert_eq!(blocked.await.unwrap().status(), 401);
    assert_eq!(redeem(&app, &c, &code).await.status(), 401);
}

use super::*;

async fn silent(_: &str, _: &str) -> Result<()> {
    panic!("unexpected send")
}
#[tokio::test]
async fn changes_in_flight() -> Result<()> {
    for change in [
        "role='superadmin'",
        "role='admin'",
        "twoFactorEnabled=1",
        "banned=1",
        "phoneNumberVerified=0",
        "phoneNumber=NULL,phoneNumberVerified=0,role='virtual'",
    ] {
        let (p, c) = setup().await?;
        let code = capture(&p, &c).await?;
        c.execute(&format!("UPDATE user SET {change}"), ()).await?;
        assert_eq!(
            p.verify(&c, ip(), check(&code), never).await,
            Err(Error::Forbidden)
        );
        c.execute("DELETE FROM phone_rate", ()).await?;
        p.send(&c, ip(), send(N), silent).await?;
    }
    Ok(())
}
#[tokio::test]
async fn privileged_membership() -> Result<()> {
    let (p, c) = setup().await?;
    let org = Uuid::now_v7().to_string();
    c.execute(
        "INSERT INTO organization(id,name,slug,createdAt) VALUES(?,'Test','test',0)",
        [org.clone()],
    )
    .await?;
    c.execute(
        "INSERT INTO member SELECT ?,id,?,'member',0 FROM user",
        params![Uuid::now_v7().to_string(), org],
    )
    .await?;
    let code = capture(&p, &c).await?;
    c.execute("UPDATE member SET role='owner'", ()).await?;
    assert_eq!(
        p.verify(&c, ip(), check(&code), never).await,
        Err(Error::Forbidden)
    );
    c.execute("UPDATE member SET role='member'", ()).await?;
    assert_eq!(
        p.verify(&c, ip(), check(&code), never).await,
        Err(Error::Missing)
    );
    Ok(())
}
#[tokio::test]
async fn number_caps() -> Result<()> {
    let (p, c) = setup().await?;
    let code = capture(&p, &c).await?;
    let other = "192.0.2.2".parse().unwrap();
    assert_eq!(
        p.send(&c, other, send(N), silent).await,
        Err(Error::Limited)
    );
    let wrong = if code == "000000" { "000001" } else { "000000" };
    for _ in 0..5 {
        assert_eq!(
            p.verify(&c, ip(), check(wrong), never).await,
            Err(Error::Invalid)
        );
    }
    assert_eq!(
        p.verify(&c, other, check(&code), never).await,
        Err(Error::Limited)
    );
    c.execute("DELETE FROM phone_rate", ()).await?;
    assert_eq!(
        p.verify(&c, other, check(&code), never).await,
        Err(Error::Limited)
    );
    Ok(())
}
#[tokio::test]
async fn unknown_and_peer_caps() -> Result<()> {
    let (p, c) = setup().await?;
    for i in 0..25 {
        let n = format!("+120255500{i:02}");
        if i < 10 {
            p.send(&c, ip(), send(&n), silent).await?;
        }
        let input = VerifyBody {
            phone_number: n,
            code: "000000".into(),
        };
        assert_eq!(
            p.verify(&c, ip(), input, never).await,
            Err(Error::Forbidden)
        );
    }
    assert_eq!(p.send(&c, ip(), send(N), silent).await, Err(Error::Limited));
    assert_eq!(
        p.verify(&c, ip(), check("000000"), never).await,
        Err(Error::Limited)
    );
    assert_eq!(
        c.query("SELECT count(*) FROM user", ())
            .await?
            .next()
            .await?
            .unwrap()
            .get::<i64>(0)?,
        1
    );
    Ok(())
}

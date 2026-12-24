use super::*;
use serde_json::{Value, to_value};
#[test]
fn upstream() {
    let cases: Vec<Value> = include_str!("native.jsonl")
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    let get = |name: &str| cases.iter().find(|x| x["id"] == name).unwrap();
    for (id, error) in [
        ("invalid", Error::InvalidNumber),
        ("wrong", Error::Invalid),
        ("missing", Error::Missing),
        ("replay", Error::Missing),
        ("expired", Error::Expired),
    ] {
        let (status, body) = error.wire();
        assert_eq!(get(id)["status"], status);
        assert_eq!(get(id)["response"], to_value(body).unwrap());
    }
    assert_eq!(get("send")["response"], to_value(wire::SENT).unwrap());
    assert_eq!(get("send")["path"], format!("/api/auth{}", wire::SEND));
    assert_eq!(get("verify")["path"], format!("/api/auth{}", wire::VERIFY));
    assert_eq!(get("verify")["cookieSet"], true);
    assert_eq!(get("guess6")["status"], 403);
    assert_eq!(Error::Limited.wire().0, 429);
}
#[tokio::test]
async fn reject_optional_fields() -> Result<()> {
    let (p, c) = setup().await?;
    assert!(
        serde_json::from_str::<VerifyBody>(
            r#"{"phoneNumber":"+12025550142","code":"123456","updatePhoneNumber":true}"#
        )
        .is_err()
    );
    assert_eq!(
        p.send(&c, ip(), send("+442000000000"), async |_, _| panic!())
            .await,
        Err(Error::InvalidNumber)
    );
    for code in ["12345", "１２３４５６", "00000a"] {
        assert_eq!(
            p.verify(&c, ip(), check(code), never).await,
            Err(Error::BadBody)
        );
    }
    assert!(Phone::new(&[0; 32]).is_err());
    Ok(())
}
#[tokio::test]
async fn failed_issuer_rolls_back() -> Result<()> {
    let (p, c) = setup().await?;
    let code = capture(&p, &c).await?;
    let r: Result<()> = p
        .verify(&c, ip(), check(&code), async |t, _| {
            #[cfg(feature = "postgres")]
            let t = t.sqlite()?;
            t.execute("UPDATE user SET banned=1", ()).await?;
            Err(Error::Unavailable)
        })
        .await;
    assert_eq!(r, Err(Error::Unavailable));
    assert!(
        eligible(p.adapter, &c.auth_connection(), N)
            .await?
            .is_some()
    );
    p.verify(&c, ip(), check(&code), async |_, _| Ok(())).await
}
#[tokio::test]
async fn resend_limits_and_pending() -> Result<()> {
    let (p, c) = setup().await?;
    p.send(&c, ip(), send(N), async |_, code| {
        assert_eq!(
            p.verify(&c, ip(), check(code), never).await,
            Err(Error::Missing)
        );
        Ok(())
    })
    .await?;
    for _ in 0..2 {
        c.execute("UPDATE phone_rate SET at=at-61000", ()).await?;
        capture(&p, &c).await?;
    }
    c.execute("UPDATE phone_rate SET at=at-61000", ()).await?;
    assert_eq!(
        p.send(&c, ip(), send(N), async |_, _| panic!()).await,
        Err(Error::Limited)
    );
    Ok(())
}

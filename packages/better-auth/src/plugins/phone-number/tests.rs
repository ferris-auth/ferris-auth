use super::*;
use libsql::Connection;
const N: &str = "+12025550142";
fn ip() -> IpAddr {
    "192.0.2.1".parse().unwrap()
}
fn send(n: &str) -> SendBody {
    SendBody {
        phone_number: n.into(),
    }
}
fn check(code: &str) -> VerifyBody {
    VerifyBody {
        phone_number: N.into(),
        code: code.into(),
    }
}
async fn setup() -> Result<(Phone, Connection)> {
    let db = libsql::Builder::new_local(":memory:").build().await?;
    let c = db.connect()?;
    c.execute_batch("PRAGMA foreign_keys=ON;").await?;
    c.execute_batch(include_str!("../../db/core.sql")).await?;
    c.execute_batch(include_str!("../organization/models.sql"))
        .await?;
    c.execute_batch(SCHEMA).await?;
    c.execute(
        "INSERT INTO user(id,name,email,createdAt,updatedAt,phoneNumber,phoneNumberVerified)
 VALUES(?,'Test','test@example.invalid',0,0,?,1)",
        params![Uuid::now_v7().to_string(), N],
    )
    .await?;
    let phone = Phone::new(&[7; 32])?;
    #[cfg(feature = "sea-orm")]
    let phone = phone.with_adapter(crate::adapters::SeaOrmAdapter.into());
    Ok((phone, c))
}
async fn capture(p: &Phone, c: &Connection) -> Result<String> {
    let mut issued = String::new();
    p.send(c, ip(), send(N), async |n, code| {
        assert_eq!(n, N);
        issued.push_str(code);
        Ok(())
    })
    .await?;
    assert!(issued.len() == 6 && issued.bytes().all(|b| b.is_ascii_digit()));
    Ok(issued)
}
async fn never(_: &crate::storage::Connection, _: &str) -> Result<()> {
    panic!("unexpected callback")
}
#[tokio::test]
async fn success_then_replay() -> Result<()> {
    let (p, c) = setup().await?;
    let code = capture(&p, &c).await?;
    let row = c
        .query("SELECT length(digest),expires,id FROM phone_otp", ())
        .await?
        .next()
        .await?
        .unwrap();
    assert_eq!(row.get::<i64>(0)?, 32);
    assert!(
        (295000..=300000)
            .contains(&(row.get::<i64>(1)? - now(p.adapter, &c.auth_connection()).await?))
    );
    assert_eq!(
        Uuid::parse_str(&row.get::<String>(2)?)
            .unwrap()
            .get_version_num(),
        7
    );
    let wrong = if code == "000000" { "000001" } else { "000000" };
    assert_eq!(
        p.verify(&c, ip(), check(wrong), never).await,
        Err(Error::Invalid)
    );
    p.verify(&c, ip(), check(&code), async |t, id| {
        #[cfg(feature = "postgres")]
        let sql = t.sqlite()?;
        #[cfg(not(feature = "postgres"))]
        let sql = t;
        assert_eq!(eligible(p.adapter, t, N).await?.as_deref(), Some(id));
        assert!(
            sql.query("SELECT id FROM phone_otp", ())
                .await?
                .next()
                .await?
                .is_none()
        );
        Ok(())
    })
    .await?;
    assert_eq!(
        p.verify(&c, ip(), check(&code), never).await,
        Err(Error::Missing)
    );
    Ok(())
}
#[tokio::test]
async fn expired_or_failed() -> Result<()> {
    let (p, c) = setup().await?;
    let code = capture(&p, &c).await?;
    c.execute("UPDATE phone_otp SET expires=expires-300001", ())
        .await?;
    assert_eq!(
        p.verify(&c, ip(), check(&code), never).await,
        Err(Error::Expired)
    );
    let (p, c) = setup().await?;
    let err = p
        .send(&c, ip(), send(N), async |_, _| Err(Error::Unavailable))
        .await;
    assert_eq!(err, Err(Error::Unavailable));
    assert_eq!(
        p.verify(&c, ip(), check("012345"), never).await,
        Err(Error::Missing)
    );
    Ok(())
}
mod contract;
mod policy;

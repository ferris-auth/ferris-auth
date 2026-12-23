use super::*;
use ring::rand::{SecureRandom, SystemRandom};
use zeroize::Zeroizing;
fn pin() -> Result<Zeroizing<String>> {
    let mut code = Zeroizing::new(String::new());
    let rng = SystemRandom::new();
    while code.len() < 6 {
        let mut byte = [0];
        rng.fill(&mut byte).map_err(|_| Error::Unavailable)?;
        if byte[0] < 250 {
            code.push((b'0' + byte[0] % 10) as char);
        }
    }
    Ok(code)
}
impl Phone {
    pub async fn send(
        &self,
        c: &Connection,
        ip: IpAddr,
        input: SendBody,
        deliver: impl AsyncFnOnce(&str, &str) -> Result<()>,
    ) -> Result<()> {
        let n = &input.phone_number;
        self.limit(c, ip, n, true).await?;
        let t = begin(c).await?;
        let Some(user) = eligible(&t, n).await? else {
            t.commit().await?;
            return Ok(());
        };
        let id = Uuid::now_v7().to_string();
        let code = pin()?;
        let data = Zeroizing::new(format!("otp/{id}/{user}/{n}/{}", code.as_str()));
        let tag = hmac::sign(&self.0, data.as_bytes());
        t.execute(
            "INSERT OR REPLACE INTO phone_otp(userId,id,digest,expires) VALUES(?,?,?,?)",
            params![user, id.clone(), tag.as_ref(), now(&t).await? + 300000],
        )
        .await?;
        t.commit().await?;
        // A pending challenge cannot be redeemed, even on timeout or cancellation.
        if deliver(n, &code).await.is_err() {
            c.execute("DELETE FROM phone_otp WHERE id=?", [id]).await?;
            return Err(Error::Unavailable);
        }
        if c.execute(
            "UPDATE phone_otp SET sent=1 WHERE id=? AND expires>?",
            params![id, now(c).await?],
        )
        .await?
            != 1
        {
            return Err(Error::Unavailable);
        }
        Ok(())
    }
}

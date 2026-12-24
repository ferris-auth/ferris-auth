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
        c: &impl Source,
        ip: IpAddr,
        input: SendBody,
        deliver: impl AsyncFnOnce(&str, &str) -> Result<()>,
    ) -> Result<()> {
        let c = &*c.auth_connection();
        let n = &input.phone_number;
        self.limit(c, ip, n, true).await?;
        let t = begin(c).await?;
        let Some(user) = eligible(self.adapter, &t, n).await? else {
            t.commit().await?;
            return Ok(());
        };
        let id = Uuid::now_v7().to_string();
        let code = pin()?;
        let data = Zeroizing::new(format!("otp/{id}/{user}/{n}/{}", code.as_str()));
        let tag = hmac::sign(&self.key, data.as_bytes());
        self.adapter
            .execute(
                &t,
                Operation::Phone(Op::Store {
                    user: &user,
                    id: &id,
                    digest: tag.as_ref(),
                    expires: now(self.adapter, &t).await? + 300000,
                }),
            )
            .await?;
        t.commit().await?;
        // A pending challenge cannot be redeemed, even on timeout or cancellation.
        if deliver(n, &code).await.is_err() {
            self.adapter
                .execute(c, Operation::Phone(Op::Delete(&id)))
                .await?;
            return Err(Error::Unavailable);
        }
        if self
            .adapter
            .execute(
                c,
                Operation::Phone(Op::Sent(&id, now(self.adapter, c).await?)),
            )
            .await?
            != 1
        {
            return Err(Error::Unavailable);
        }
        Ok(())
    }
}

use super::*;
use zeroize::Zeroizing;
impl Phone {
    // Callback must use the supplied transaction and return an unpublished response.
    pub async fn verify<T>(
        &self,
        c: &Connection,
        ip: IpAddr,
        input: VerifyBody,
        issue: impl AsyncFnOnce(&Connection, &str) -> Result<T>,
    ) -> Result<T> {
        let n = &input.phone_number;
        let code = Zeroizing::new(input.code);
        self.limit(c, ip, n, false).await?;
        if code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::BadBody);
        }
        let t = begin(c).await?;
        let user = eligible(&t, n).await?.ok_or(Error::Forbidden)?;
        let row = t
            .query(
                "SELECT id,digest,expires,attempts FROM phone_otp
      WHERE userId=? AND sent=1",
                [user.clone()],
            )
            .await?
            .next()
            .await?
            .ok_or(Error::Missing)?;
        let id: String = row.get(0)?;
        let digest: Vec<u8> = row.get(1)?;
        let expires: i64 = row.get(2)?;
        let attempts: i64 = row.get(3)?;
        let data = Zeroizing::new(format!("otp/{id}/{user}/{n}/{}", code.as_str()));
        let expired = expires <= now(&t).await?;
        if !expired && attempts < 5 && hmac::verify(&self.0, data.as_bytes(), &digest).is_err() {
            t.execute("UPDATE phone_otp SET attempts=attempts+1 WHERE id=?", [id])
                .await?;
            t.commit().await?;
            return Err(Error::Invalid);
        }
        if t.execute("DELETE FROM phone_otp WHERE id=?", [id]).await? != 1 {
            return Err(Error::Missing);
        }
        if expired || attempts >= 5 {
            t.commit().await?;
            return Err(if expired {
                Error::Expired
            } else {
                Error::Limited
            });
        }
        let response = issue(&t, &user).await?;
        t.commit().await?;
        Ok(response)
    }
}

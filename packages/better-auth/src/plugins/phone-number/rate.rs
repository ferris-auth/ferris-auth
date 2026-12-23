use super::*;
impl Phone {
    async fn charge(
        &self,
        c: &Connection,
        scope: String,
        at: i64,
        cap: i64,
        span: i64,
    ) -> Result<bool> {
        let key = hmac::sign(&self.0, scope.as_bytes());
        Ok(c.execute(
            "INSERT INTO phone_rate(bucket,at) SELECT ?1,?2
     WHERE (SELECT count(*) FROM phone_rate WHERE bucket=?1 AND at>?3)<?4",
            params![key.as_ref(), at, at - span, cap],
        )
        .await?
            == 1)
    }
    pub(super) async fn limit(
        &self,
        c: &Connection,
        ip: IpAddr,
        n: &str,
        send: bool,
    ) -> Result<()> {
        let t = begin(c).await?;
        let at = now(&t).await?;
        t.execute("DELETE FROM phone_rate WHERE at<=?", [at - 300000])
            .await?;
        t.execute("DELETE FROM phone_otp WHERE expires<=?", [at - 300000])
            .await?;
        let ip = ip.to_canonical();
        let allowed = self
            .charge(
                &t,
                format!("ip/{send}/{ip}"),
                at,
                if send { 10 } else { 25 },
                300000,
            )
            .await?
            && (!valid(n)
                || (self
                    .charge(
                        &t,
                        format!("number/{send}/{n}"),
                        at,
                        if send { 3 } else { 5 },
                        300000,
                    )
                    .await?
                    && (!send || self.charge(&t, format!("resend/{n}"), at, 1, 60000).await?)));
        t.commit().await?;
        if !allowed {
            return Err(Error::Limited);
        }
        if !valid(n) {
            return Err(Error::InvalidNumber);
        }
        Ok(())
    }
}

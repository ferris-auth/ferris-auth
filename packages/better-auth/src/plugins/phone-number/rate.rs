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
        let key = hmac::sign(&self.key, scope.as_bytes());
        Ok(self
            .adapter
            .execute(
                c,
                Operation::Phone(Op::Charge {
                    bucket: key.as_ref(),
                    at,
                    since: at - span,
                    cap,
                }),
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
        let at = now(self.adapter, &t).await?;
        self.adapter
            .execute(&t, Operation::Phone(Op::PruneRate(at - 300000)))
            .await?;
        self.adapter
            .execute(&t, Operation::Phone(Op::PruneOtp(at - 300000)))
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

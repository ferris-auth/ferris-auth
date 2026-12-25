use super::*;
use auth_sea_orm::sea_query::JoinType;
impl Key {
    pub(super) async fn browser_account(&self, db: &Connection, h: &HeaderMap) -> Result<Account> {
        let cookie = singleton(h, "cookie").ok_or(Denied)?;
        ensure(
            cookie
                .split(';')
                .filter(|s| s.trim().starts_with("__Host-better-auth.session_token="))
                .count()
                == 1,
        )?;
        let key = session_digest(h).ok_or(Denied)?;
        self.account(db, "token", &key).await
    }
    pub(super) async fn account(
        &self,
        db: &Connection,
        field: &'static str,
        v: &str,
    ) -> Result<Account> {
        let mut q = Query::select();
        q.columns([("s", "userId"), ("s", "activeOrganizationId")])
            .expr_as(Expr::col(("m", "id")), "membershipId")
            .columns([("s", "id"), ("m", "role"), ("s", "home")])
            .expr_as(Expr::col(("u", "role")), "platformRole")
            .from_as("eligible_session", "s")
            .join_as(
                JoinType::InnerJoin,
                "user",
                "u",
                Expr::col(("u", "id")).equals(("s", "userId")),
            )
            .join_as(
                JoinType::InnerJoin,
                "member",
                "m",
                Expr::col(("m", "organizationId"))
                    .equals(("s", "activeOrganizationId"))
                    .and(Expr::col(("m", "userId")).equals(("s", "userId"))),
            )
            .and_where(Expr::col(("s", field)).eq(v))
            .and_where(Expr::col(("s", "allowedFrom")).lte(now_millis()))
            .and_where(Expr::col(("s", "expiresAt")).gt(now_millis()));
        let r = one(db, &q).await?;
        Ok(Account {
            user: r.get(0)?,
            organization: r.get(1)?,
            membership: r.get(2)?,
            session: r.get(3)?,
            role: r.get(4)?,
            platform_role: r.get(6)?,
            home: r.get::<i64>(5)? == 1,
        })
    }
}

impl oauth::Host for Key {
    fn resolve<'a>(&'a self, c: &'a Connection, lookup: oauth::Lookup<'a>) -> oauth::Resolved<'a> {
        Box::pin(async move {
            match lookup {
                oauth::Lookup::Browser(h) => self.browser_account(c, h).await,
                oauth::Lookup::Session(id) => self.account(c, "id", id).await,
            }
        })
    }
    fn public_key(&self) -> Value {
        self.jwk.clone()
    }
    fn issue(&self, typ: &str, v: &Value) -> Option<String> {
        Key::issue(self, typ, v)
    }
    fn verify(&self, raw: &str, typ: &str, iss: &str, aud: &str) -> Option<Value> {
        Key::verify(self, raw, typ, iss, aud)
    }
}

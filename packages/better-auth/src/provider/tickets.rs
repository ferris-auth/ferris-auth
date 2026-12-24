use super::*;

/// The same UUIDv7 links one approved code and one consent. The code itself
/// is an independent opaque nonce. Only its digest is persisted.
#[derive(Serialize, Deserialize)]
pub struct Grant {
    pub request: Request,
    pub id: String,
    pub session: String,
    pub binding: String,
}

pub fn binding(a: &Account, client: &str) -> String {
    digest(
        &json!([
            client,
            a.user,
            a.session,
            a.membership,
            a.organization,
            a.role,
            a.platform_role
        ])
        .to_string(),
    )
}

impl Grant {
    pub async fn store(&self, c: &Connection, kind: &str, seconds: i64) -> Result<String> {
        let raw = random_token();
        let name = format!("{kind}:{}", digest(&raw));
        let t = now_millis();
        let mut q = Query::insert();
        q.into_table("verification")
            .columns([
                "id",
                "identifier",
                "value",
                "expiresAt",
                "createdAt",
                "updatedAt",
            ])
            .values_panic([
                self.id.clone().into(),
                name.into(),
                serde_json::to_string(self).map_err(|_| Denied)?.into(),
                (t + seconds * 1000).into(),
                t.into(),
                t.into(),
            ]);
        write(c, &q).await?;
        Ok(raw)
    }

    pub async fn take(c: &Connection, kind: &str, raw: &str) -> Result<Self> {
        ensure(raw.len() == 43)?;
        let name = format!("{kind}:{}", digest(raw));
        let mut q = Query::select();
        q.columns(["id", "value"])
            .from("verification")
            .and_where(Expr::col("identifier").eq(name.as_str()))
            .and_where(Expr::col("expiresAt").gt(now_millis()));
        let row = one(c, &q).await?;
        let id = row.get::<String>(0)?;
        let g: Self = serde_json::from_str(&row.get::<String>(1)?).map_err(|_| Denied)?;
        drop(row);
        ensure(g.id == id)?;
        let mut q = Query::delete();
        q.from_table("verification")
            .and_where(Expr::col("id").eq(id))
            .and_where(Expr::col("identifier").eq(name))
            .and_where(Expr::col("expiresAt").gt(now_millis()));
        write(c, &q).await?;
        Ok(g)
    }
    pub async fn validate(&self, s: &Server, c: &Connection, a: &Account) -> Result<()> {
        s.approved(a)?;
        let current = s.binding(c).await?;
        ensure(
            self.session == a.session
                && self.binding == binding(a, &current)
                && self.request.matches(s.client()?),
        )
    }
}

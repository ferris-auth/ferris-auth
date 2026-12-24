use super::{
    record::{PREFIX, Record},
    *,
};
use auth_sea_orm::{
    SeaOrmAdapter, StatementBuilder,
    sea_query::{Expr, ExprTrait, Order, Query},
};

const COLS: [&str; 7] = [
    "id",
    "publicKey",
    "privateKey",
    "createdAt",
    "expiresAt",
    "alg",
    "crv",
];

async fn write(c: &Connection, q: &impl StatementBuilder) -> Option<()> {
    #[cfg(feature = "postgres")]
    if c.is_postgres() {
        return (c
            .execute_pg(sea_orm::DbBackend::Postgres.build(q))
            .await
            .ok()?
            == 1)
            .then_some(());
    }
    #[cfg(feature = "postgres")]
    let c = c.sqlite().ok()?;
    (SeaOrmAdapter.write(c, q).await.ok()? == 1).then_some(())
}

async fn read(c: &Connection, q: &impl StatementBuilder) -> libsql::Result<crate::storage::Rows> {
    #[cfg(feature = "postgres")]
    if c.is_postgres() {
        return c.query_pg(sea_orm::DbBackend::Postgres.build(q)).await;
    }
    #[cfg(feature = "postgres")]
    return SeaOrmAdapter
        .read(c.sqlite()?, q)
        .await
        .map(crate::storage::Rows::libsql);
    #[cfg(not(feature = "postgres"))]
    SeaOrmAdapter.read(c, q).await
}

impl StoredJwt {
    pub(super) async fn rows(&self, c: &Connection, t: i64) -> Option<Vec<Record>> {
        let mut q = Query::select();
        q.columns(COLS)
            .from("jwks")
            .and_where(Expr::col("privateKey").like(format!("{PREFIX}%")))
            .order_by("createdAt", Order::Desc)
            .order_by("id", Order::Desc);
        let mut rows = read(c, &q).await.ok()?;
        let mut out = vec![];
        let mut found = false;
        while let Some(row) = rows.next().await.ok()? {
            found = true;
            let expiry: Option<i64> = row.get(4).ok()?;
            if row
                .get::<String>(2)
                .ok()?
                .starts_with(&format!("{PREFIX}retired:"))
                && expiry.is_some_and(|e| e <= t - 1000 * i64::from(self.options.grace))
            {
                continue;
            }
            out.push(self.open(&row)?);
        }
        (!found || !out.is_empty()).then_some(out)
    }
    pub(super) async fn insert(&self, c: &Connection, r: &Record) -> Option<()> {
        let mut q = Query::insert();
        q.into_table("jwks").columns(COLS).values_panic([
            r.key.id.clone().into(),
            r.key.jwk.to_string().into(),
            self.seal(r)?.into(),
            r.created.into(),
            r.expires.into(),
            "EdDSA".into(),
            "Ed25519".into(),
        ]);
        write(c, &q).await
    }
    pub(super) async fn retire(&self, c: &Connection, r: &mut Record, t: i64) -> Option<()> {
        r.expires = Some(t);
        r.retired = true;
        let mut q = Query::update();
        q.table("jwks")
            .value("expiresAt", t)
            .value("privateKey", self.seal(r)?)
            .and_where(Expr::col("id").eq(r.key.id.as_str()));
        write(c, &q).await
    }
}

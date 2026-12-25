use super::*;
use axum::{body::Bytes, response::Redirect};
use provision::list;
use tickets::Grant;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Choice {
    approval: String,
    accept: bool,
}

pub async fn consent(State(s): State<Arc<Server>>, h: HeaderMap, b: Bytes) -> Result<Response> {
    origin(&h, &s.origin)?;
    let choice: Choice = form(&h, &b)?;
    let c = s.connection()?;
    db::run(&c, async |tx| {
        let a = s.browser_account(tx, &h).await?;
        let g = Grant::take(tx, "approval", &choice.approval).await?;
        g.validate(&s, tx, &a).await?;
        let cl = s.client()?;
        let mut out = secure(&cl.redirect).ok_or(Denied)?;
        out.query_pairs_mut()
            .append_pair("state", &g.request.state)
            .append_pair("iss", &s.issuer);
        if choice.accept {
            let now = now_millis() / 1000 * 1000;
            let mut q = Query::insert();
            q.into_table("oauthConsent")
                .columns([
                    "id",
                    "clientId",
                    "userId",
                    "referenceId",
                    "resources",
                    "scopes",
                    "createdAt",
                    "updatedAt",
                ])
                .values_panic([
                    g.id.clone().into(),
                    cl.id.clone().into(),
                    a.user.into(),
                    a.organization.into(),
                    list(&cl.resource).into(),
                    list(&cl.scope).into(),
                    now.into(),
                    now.into(),
                ]);
            write(tx, &q).await?;
            let code = g.store(tx, "code", 60).await?;
            out.query_pairs_mut().append_pair("code", &code);
        } else {
            out.query_pairs_mut().append_pair("error", "access_denied");
        }
        Ok(Redirect::to(out.as_str()).into_response())
    })
    .await
}

pub async fn valid(c: &Connection, cl: &Client, a: &Account, id: &str) -> Result<()> {
    let mut q = Query::select();
    q.column("id")
        .from("oauthConsent")
        .and_where(Expr::col("id").eq(id))
        .and_where(Expr::col("clientId").eq(cl.id.as_str()))
        .and_where(Expr::col("userId").eq(a.user.as_str()))
        .and_where(Expr::col("referenceId").eq(a.organization.as_str()))
        .and_where(Expr::col("scopes").eq(list(&cl.scope)))
        .and_where(Expr::col("resources").eq(list(&cl.resource)));
    one(c, &q).await?;
    Ok(())
}

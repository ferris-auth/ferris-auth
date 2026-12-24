use super::*;
use axum::{body::Bytes, extract::Query as Params};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct End {
    id_token_hint: Option<String>,
    client_id: Option<String>,
    #[serde(rename = "state")]
    _state: Option<String>,
}

pub(super) async fn start(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Params(data): Params<End>,
) -> Result<Response> {
    finish(s, h, Some(data)).await
}

pub(super) async fn submit(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    b: Bytes,
) -> Result<Response> {
    let data = if singleton(&h, "content-type").and_then(|x| x.split(';').next())
        == Some("application/json")
    {
        serde_json::from_slice(&b).map_err(|_| Denied)?
    } else {
        form(&h, &b)?
    };
    finish(s, h, Some(data)).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Action {
    action: String,
}

pub(super) async fn confirm(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    b: Bytes,
) -> Result<Response> {
    origin(&h, &s.origin)?;
    ensure(form::<Action>(&h, &b)?.action == "confirm")?;
    finish(s, h, None).await
}

async fn finish(s: Arc<Server>, h: HeaderMap, data: Option<End>) -> Result<Response> {
    let client = &s.client()?.id;
    let c = s.connection()?;
    db::run(&c, async |tx| {
        let a = s.browser_account(tx, &h).await?;
        s.approved(&a)?;
        let binding = tickets::binding(&a, &s.binding(tx).await?);
        let mut q = Query::select();
        q.column("id")
            .from("oauthClient")
            .and_where(Expr::col("clientId").eq(client.as_str()))
            .and_where(Expr::col("enableEndSession").eq(true));
        one(tx, &q).await?;
        if let Some(input) = data {
            ensure(input.client_id.as_ref().is_none_or(|v| v == client))?;
            let matched = input
                .id_token_hint
                .as_deref()
                .and_then(|raw| s.key.verify(raw, "JWT", &s.issuer, client))
                .is_some_and(|v| v["sid"] == a.session && v["sub"] == a.user);
            if !matched {
                return confirmation::page(&s, &h, &binding);
            }
        } else {
            confirmation::verify(&s, &h, &binding)?;
        }
        let mut del = Query::delete();
        del.from_table("session")
            .and_where(Expr::col("id").eq(a.session))
            .and_where(Expr::col("userId").eq(a.user));
        write(tx, &del).await?;
        confirmation::clear()
    })
    .await
}

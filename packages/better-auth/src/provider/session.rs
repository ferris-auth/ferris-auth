use super::*;
pub async fn token(State(s): State<Arc<Server>>, h: HeaderMap) -> Result<Json<Value>> {
    origin(&h, &s.browser)?;
    let c = s.connection()?;
    let tx = db::begin(&c).await?;
    s.live_key(&tx).await?;
    let a = s.browser_account(&tx, &h).await?;
    let raw = s.sign(
        &a,
        &id(),
        &tickets::binding(&a, "session"),
        false,
        now_millis() / 1000,
    )?;
    tx.commit().await?;
    Ok(Json(json!({"token":raw})))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verify {
    token: String,
}

pub async fn verify(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Json(b): Json<Verify>,
) -> Result<Json<Value>> {
    machine(&h)?;
    let v = s.verified(&b.token, false)?;
    let c = s.connection()?;
    let tx = db::begin(&c).await?;
    s.live_key(&tx).await?;
    let a = s.account(&tx, "id", claims::text(&v, "sid")?).await?;
    ensure(v["sub"] == a.user && v["binding"] == tickets::binding(&a, "session"))?;
    tx.commit().await?;
    Ok(Json(json!({"payload":v})))
}

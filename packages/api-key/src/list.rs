use super::*;
use auth_core::storage::keys::{KeyList, KeyPage, KeySort};

fn number(body: &Value, key: &str) -> Result<Option<i64>> {
    let Some(value) = body.get(key) else {
        return Ok(None);
    };
    let parsed = match value {
        Value::String(raw) => raw.parse::<i64>().ok(),
        other => other.as_i64(),
    };
    parsed
        .filter(|n| *n >= 0)
        .map(Some)
        .ok_or_else(|| err(400, "INVALID_INPUT"))
}

fn page(body: &Value) -> Result<KeyPage> {
    let sort = match body.get("sortBy").map(Value::as_str) {
        None | Some(Some("id")) => KeySort::Id,
        Some(Some("name")) => KeySort::Name,
        Some(Some("createdAt")) => KeySort::CreatedAt,
        Some(Some("expiresAt")) => KeySort::ExpiresAt,
        Some(Some("updatedAt")) => KeySort::UpdatedAt,
        Some(Some("requestCount")) => KeySort::RequestCount,
        Some(Some("lastRequest")) => KeySort::LastRequest,
        Some(Some("remaining")) => KeySort::Remaining,
        _ => return Err(err(400, "INVALID_INPUT")),
    };
    let descending = match body.get("sortDirection").map(Value::as_str) {
        None | Some(Some("asc")) => false,
        Some(Some("desc")) => true,
        _ => return Err(err(400, "INVALID_INPUT")),
    };
    Ok(KeyPage {
        sort,
        descending,
        limit: number(body, "limit")?,
        offset: number(body, "offset")?,
    })
}

pub(super) async fn read(
    db: Store<'_, impl Compiler>,
    actor: &Actor,
    body: &Value,
    config: &str,
    reference: &str,
) -> Result<Value> {
    let p = page(body)?;
    let scope = KeyList {
        config,
        reference,
        organization: &actor.org,
        user: &actor.user,
    };
    let total = db
        .query(Op::Count(scope))
        .await?
        .next()
        .await?
        .ok_or(err(500, "DATABASE_ERROR"))?
        .get::<i64>(0)?;
    let mut ids = db.query(Op::List(scope, p)).await?;
    let mut keys = Vec::new();
    while let Some(row) = ids.next().await? {
        keys.push(output::load(db, &row.get::<String>(0)?).await?);
    }
    let mut result = json!({"apiKeys":keys,"total":total});
    for (field, value) in [("limit", p.limit), ("offset", p.offset)] {
        if let Some(n) = value {
            result[field] = json!(n);
        }
    }
    Ok(result)
}

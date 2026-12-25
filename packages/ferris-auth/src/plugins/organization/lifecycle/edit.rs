use super::*;
use webauthn_rs::prelude::Url;

pub(super) async fn apply(
    adapter: Adapter,
    db: &Connection,
    mut row: Value,
    data: &Value,
) -> Result<Value> {
    let invalid = || err(400, "VALIDATION_ERROR");
    let fields = data.as_object().ok_or_else(invalid)?;
    for (key, value) in fields {
        match key.as_str() {
            "slug" | "name" => {
                input(data, key)?;
            }
            "logo" if value.is_null() => {}
            "logo" => {
                let url = Url::parse(value.as_str().ok_or_else(invalid)?).map_err(|_| invalid())?;
                if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
                    return Err(invalid());
                }
            }
            "metadata" if value.is_object() => {
                row["metadata"] = Value::String(value.to_string());
                continue;
            }
            "metadata" => return Err(invalid()),
            _ => continue,
        }
        row[key] = value.clone();
    }
    let org = input(&row, "id")?;
    let slug = input(&row, "slug")?;
    if data.get("slug").is_some() {
        if !provision::valid_slug(slug) {
            return Err(invalid());
        }
        if let Some(prior) = adapter
            .query(db, Operation::Org(Op::Slug(slug)))
            .await?
            .next()
            .await?
        {
            if prior.get::<String>(0)? != org {
                return Err(err(400, "ORGANIZATION_SLUG_ALREADY_TAKEN"));
            }
        }
    }
    let edit = Change::Edit {
        org,
        name: input(&row, "name")?,
        slug,
        logo: row["logo"].as_str(),
        metadata: row["metadata"].as_str(),
    };
    if adapter.execute(db, Operation::Org(Op::Lifecycle(edit))).await? != 1 {
        return Err(err(400, "ORGANIZATION_NOT_FOUND"));
    }
    if let Some(raw) = row["metadata"].as_str() {
        row["metadata"] = serde_json::from_str(raw).map_err(|_| err(500, "DATABASE_ERROR"))?;
    } else if let Some(object) = row.as_object_mut() {
        object.remove("metadata");
    }
    Ok(row)
}

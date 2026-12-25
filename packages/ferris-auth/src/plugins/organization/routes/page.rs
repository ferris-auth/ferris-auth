use super::*;

fn number(body: &Value, key: &str, default: usize) -> Result<usize> {
    match body.get(key) {
        None => Ok(default),
        Some(v) => v
            .as_str()
            .and_then(|n| n.parse().ok())
            .or_else(|| v.as_u64().and_then(|n| n.try_into().ok()))
            .ok_or(err(400, "VALIDATION_ERROR")),
    }
}
pub(super) fn page(mut members: Vec<Value>, body: &Value) -> Result<Value> {
    let field = |key: &str| -> Result<&str> {
        match body[key].as_str() {
            Some(s @ ("role" | "userId" | "id" | "organizationId" | "createdAt")) => Ok(s),
            _ => Err(err(400, "VALIDATION_ERROR")),
        }
    };
    if body.get("filterField").is_some() {
        let f = field("filterField")?;
        let value = input(body, "filterValue")?;
        let op = body["filterOperator"].as_str().unwrap_or("eq");
        if !matches!(
            op,
            "eq" | "ne" | "contains" | "starts_with" | "ends_with" | "gt" | "lt" | "gte" | "lte"
        ) {
            return Err(err(400, "VALIDATION_ERROR"));
        }
        members.retain(|item| {
            let v = item[f].as_str().unwrap_or("");
            match op {
                "eq" => v == value,
                "ne" => v != value,
                "contains" => v.contains(value),
                "starts_with" => v.starts_with(value),
                "ends_with" => v.ends_with(value),
                "gt" => v > value,
                "lt" => v < value,
                "gte" => v >= value,
                _ => v <= value,
            }
        });
    }
    let reverse = match body["sortDirection"].as_str() {
        Some("desc") => true,
        None | Some("asc") => false,
        _ => return Err(err(400, "VALIDATION_ERROR")),
    };
    if body.get("sortBy").is_some() {
        let f = field("sortBy")?;
        members.sort_by(|a, b| {
            let cmp = a[f].as_str().cmp(&b[f].as_str());
            if reverse { cmp.reverse() } else { cmp }
        });
    }
    let total = members.len();
    let limit = match number(body, "limit", 100)? {
        0 => 100,
        n => n,
    };
    let offset = number(body, "offset", 0)?;
    let page: Vec<_> = members.into_iter().skip(offset).take(limit).collect();
    Ok(json!({"members":page,"total":total}))
}

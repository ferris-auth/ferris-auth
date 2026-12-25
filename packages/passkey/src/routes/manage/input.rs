use super::*;

#[cfg(test)]
mod tests;

// Match the upstream schema's issue order. Only type names and fixed field
// paths are included in errors, never client values.
fn kind(value: Option<&Value>) -> &'static str {
    match value {
        None => "undefined",
        Some(Value::Null) => "null",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
        Some(Value::Array(_)) => "array",
        Some(Value::Object(_)) => "object",
    }
}

fn field<'a>(body: &'a Value, key: &str, issues: &mut Vec<String>) -> Option<&'a str> {
    let value = body.get(key);
    if let Some(Value::String(s)) = value {
        return Some(s);
    }
    issues.push(format!(
        "[body.{key}] Invalid input: expected string, received {}",
        kind(value)
    ));
    None
}

type Failure = (Code, Json<Value>);

fn invalid(message: String) -> Failure {
    let body = json!({"code":"VALIDATION_ERROR","message":message});
    (Code::BAD_REQUEST, Json(body))
}

pub(super) fn parse(body: &Value, update: bool) -> Result<Edit<'_>, Failure> {
    if !body.is_object() {
        return Err(invalid(format!(
            "[body] Invalid input: expected object, received {}",
            kind(Some(body))
        )));
    }
    let mut issues = Vec::new();
    let id = field(body, "id", &mut issues);
    let name = if update {
        let name = field(body, "name", &mut issues)
            .map(|s| {
                // ECMAScript trim includes BOM but preserves NEXT LINE.
                s.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
            });
        if name == Some("") {
            issues.push("[body.name] Too small: expected string to have >=1 characters".into());
        } else if body["name"].as_array().is_some_and(Vec::is_empty) {
            issues.push("[body.name] Too small: expected array to have >=1 items".into());
        }
        name
    } else {
        None
    };
    match id {
        Some(id) if issues.is_empty() => Ok(Edit { id, name }),
        _ => Err(invalid(issues.join("; "))),
    }
}

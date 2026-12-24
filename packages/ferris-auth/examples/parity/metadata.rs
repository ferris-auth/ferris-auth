//! Validate the unprefixed fixture before any redaction. Never log values.
use serde_json::Value;
use std::collections::HashMap;

#[derive(Default)]
pub struct Metadata(HashMap<String, String>);

impl Metadata {
    fn check(&mut self, row: &Value, create: bool) -> Option<()> {
        let id = row.get("id")?.as_str()?;
        let start = row.get("start")?.as_str()?;
        if !row.get("prefix")?.is_null() || start.len() != 6 {
            return None;
        }
        if create {
            let raw = row.get("key")?.as_str()?;
            if raw.len() != 64
                || !raw.starts_with(start)
                || !raw
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
            {
                return None;
            }
            self.0.insert(id.into(), start.into());
        } else if row.get("key").is_some() || self.0.get(id)? != start {
            return None;
        }
        Some(())
    }

    pub fn validate(&mut self, path: &str, body: &Value) -> Option<()> {
        match path.split('?').next()? {
            "/api/auth/api-key/create" => self.check(body, true)?,
            "/api/auth/api-key/list" => {
                for row in body.get("apiKeys")?.as_array()? {
                    self.check(row, false)?;
                }
            }
            _ => {}
        }
        Some(())
    }
}

pub fn clean(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(clean),
        Value::Object(map) => {
            for (name, field) in map {
                match name.as_str() {
                    "token" | "start" | "prefix" | "key" | "secret" | "backupCodes"
                        if !field.is_null() =>
                    {
                        *field = Value::from("<redacted>")
                    }
                    _ => clean(field),
                }
            }
        }
        _ => {}
    }
}

#[test]
fn nested_and_null() {
    use serde_json::json;
    let mut m = Metadata::default();
    let mut row = json!({"id":"fixture","prefix":null,"start":"abcdef"});
    let mut create = row.clone();
    create["key"] = json!("abcdef".to_owned() + &"0".repeat(58));
    assert!(m.check(&create, true).is_some());
    assert!(m.check(&create, false).is_none());
    assert!(m.check(&row, false).is_some());
    let mut body = json!({"apiKeys":[row]});
    clean(&mut body);
    assert!(body["apiKeys"][0]["start"] == "<redacted>");
    assert!(body["apiKeys"][0]["prefix"].is_null());
    row["start"] = json!("zzzzzz");
    assert!(m.check(&row, false).is_none());
    create["prefix"] = json!("wrong");
    assert!(m.check(&create, true).is_none());
    create["prefix"] = Value::Null;
    create["start"] = json!("zzzzzz");
    assert!(m.check(&create, true).is_none());
}

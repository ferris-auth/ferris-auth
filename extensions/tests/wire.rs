mod common;
use common::*;
use serde_json::Value;

fn compare(actual: &Value, expected: &Value) {
    match expected {
        Value::Object(obj) => {
            assert_eq!(actual.as_object().unwrap().len(), obj.len());
            for (field, v) in obj {
                assert!(actual.get(field).is_some(), "missing {field}");
                compare(&actual[field], v);
            }
        }
        Value::Array(arr) => {
            let items = actual.as_array().unwrap();
            assert_eq!(items.len(), arr.len());
            for (a, b) in items.iter().zip(arr) {
                compare(a, b)
            }
        }
        Value::String(s) => {
            let a = actual.as_str().unwrap();
            if s.ends_with('Z') && s.contains('T') {
                assert!(chrono::DateTime::parse_from_rfc3339(a).is_ok());
            } else if uuid::Uuid::parse_str(s).is_ok() {
                assert_eq!(uuid::Uuid::parse_str(a).unwrap().get_version_num(), 7);
            } else if s != "<redacted>" {
                assert!(s == a)
            }
        }
        _ => assert!(actual == expected),
    }
}

#[tokio::test]
#[ignore = "requires upstream reference JSONL"]
async fn reference_projections() {
    let dir = std::env::var("AUTH_REFERENCE").unwrap();
    let f = setup().await;
    let db = &f.db;
    for file in ["organization", "keys"] {
        let lines = std::fs::read_to_string(format!("{dir}/{file}.jsonl")).unwrap();
        let mut key = Value::Null;
        let mut team = Value::Null;
        for line in lines.lines() {
            let event: Value = serde_json::from_str(line).unwrap();
            let step = event["id"].as_str().unwrap();
            if !matches!(
                step,
                "team.create"
                    | "team.list"
                    | "team.rename"
                    | "user.create"
                    | "user.list"
                    | "user.delete"
                    | "user.gone"
                    | "organization.create"
                    | "organization.list"
                    | "organization.delete"
                    | "organization.gone"
            ) {
                continue;
            }
            let path = event["path"]
                .as_str()
                .unwrap()
                .strip_prefix("/api/auth")
                .unwrap();
            let mut b = event.get("body").unwrap_or(&event["query"]).clone();
            if b.get("organizationId").is_some() {
                b["organizationId"] = json!(f.org)
            }
            if b.get("keyId").is_some() {
                b["keyId"] = key.clone()
            }
            if b.get("teamId").is_some() {
                b["teamId"] = team.clone()
            }
            let mut out = call(db, &f.owner, path, b).await.unwrap();
            if step == "team.create" {
                team = out["id"].clone()
            }
            if step == "team.list" {
                out.as_array_mut().unwrap().retain(|t| t["id"] == team);
            }
            if path == "/api-key/create" {
                key = out["id"].clone()
            }
            compare(&out, &event["response"]);
        }
    }
}

//! Exact native schema with field-specific, reviewable storage exceptions.
use std::collections::{BTreeMap, BTreeSet};

pub const FULL: &str = "core username admin organization teams two-factor passkey api-key";
const CORE: &str = include_str!("core.txt");
const FEATURES: &str = include_str!("plugins.txt");

fn physical(row: &str, pg: bool) -> String {
    let [kind, default, key, fk]: [&str; 4] = row
        .split_whitespace()
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let (kind, null) = kind.split_at(kind.len() - 1);
    let ty = match kind {
        "string" => "text",
        "boolean" if pg => "boolean",
        "boolean" | "number" | "date" => {
            if pg {
                "bigint"
            } else {
                "integer"
            }
        }
        "binary" => {
            if pg {
                "bytea"
            } else {
                "blob"
            }
        }
        other => panic!("unmapped {other}"),
    };
    let value = match default {
        "now" => "-", // app creation time, never a SQL clock
        "false" if !pg => "0",
        "true" if !pg => "1",
        _ => default,
    };
    format!("{ty}{null} {value} {key} {fk}")
}

pub fn catalog(profile: &str, pg: bool, extra: &str, rows: Vec<String>) {
    let mut policy = include_str!("policy.txt")
        .lines()
        .map(|l| l.split_once(" => ").unwrap())
        .collect::<BTreeMap<_, _>>();
    let mut expected = BTreeSet::new();
    for entry in CORE.lines().chain(FEATURES.lines()) {
        let (owner, native) = entry.split_once(' ').unwrap();
        let (name, shape) = native.split_once(' ').unwrap();
        let logical = policy.remove(native).unwrap_or(shape);
        if profile.split_whitespace().any(|v| v == owner) {
            assert!(expected.insert(format!("{name} {}", physical(logical, pg))));
        }
    }
    assert!(policy.is_empty(), "stale exceptions {policy:?}");
    if profile == FULL {
        assert_eq!(expected.len(), 115)
    }
    if profile.split_whitespace().any(|v| v == "api-key") {
        // Private provenance is exact. Keep the shared field count above separate.
        assert!(expected.insert("key_manual_disable.keyId text! - pk key_scope.keyId.CASCADE".into()));
    }
    let mut helpers = extra.split_whitespace().collect::<BTreeSet<_>>();
    let mut seen = BTreeSet::new();
    for line in rows {
        let (name, _) = line.split_once(' ').unwrap();
        if !helpers.remove(name) {
            assert!(seen.insert(line))
        }
    }
    assert!(helpers.is_empty(), "missing private state {helpers:?}");
    assert_eq!(
        expected.difference(&seen).collect::<Vec<_>>(),
        seen.difference(&expected).collect::<Vec<_>>(),
        "missing or changed vs unexpected columns"
    )
}

pub async fn sqlite(c: &libsql::Connection) -> Vec<String> {
    let mut data = c.query(include_str!("sqlite.sql"), ()).await.unwrap();
    let mut rows = Vec::new();
    while let Some(r) = data.next().await.unwrap() {
        rows.push(
            (0..5)
                .map(|i| r.get::<String>(i).unwrap())
                .collect::<Vec<_>>()
                .join(" "),
        )
    }
    rows
}

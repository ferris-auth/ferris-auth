//! Extra policy is separate from the upstream table and index definitions.
pub(in crate::auth::schema) fn uuid(col: &str) -> String {
    format!(
        "(NEW.{col} IS NOT NULL AND NOT (
      typeof(NEW.{col})='text' AND length(CAST(NEW.{col} AS BLOB))=36
      AND NEW.{col} GLOB '????????-????-7???-[89ab]???-????????????'
      AND length(replace(NEW.{col},'-',''))=32
      AND replace(NEW.{col},'-','') NOT GLOB '*[^0-9a-f]*'))"
    )
}

pub(super) fn rules(host: bool, nullable_team_date: bool) -> Vec<String> {
    let mut rules = Vec::new();
    // Only fixed, embedded rules enter these triggers. No caller-supplied identifiers.
    // Preserve the exact DDL fingerprint for existing standalone installs.
    let source = format!(
        include_str!("constraints.sql"),
        team_date = if nullable_team_date { "" } else { "NEW.updatedAt IS NULL OR " },
        seat_date = if host { "" } else { "NEW.createdAt IS NULL OR " },
        passkey_date = if host { "" } else { " OR NEW.createdAt IS NULL" },
    );
    let constraints = source
        .strip_prefix("-- table ")
        .unwrap();
    for block in constraints.split("\n-- table ") {
        let (columns, invalid) = block.split_once('\n').unwrap();
        let (table, ids) = columns.split_once(' ').unwrap_or((columns, ""));
        let invalid = invalid.trim_end();
        let mut deny = vec![uuid("id")];
        deny.extend(ids.split_whitespace().map(uuid));
        if !invalid.is_empty() {
            deny.push(invalid.into());
        }
        let deny = deny.join(" OR ");
        for event in ["INSERT", "UPDATE"] {
            rules.push(format!(
                include_str!("trigger.sql"),
                table = table,
                event = event,
                deny = deny
            ));
        }
    }
    rules
}

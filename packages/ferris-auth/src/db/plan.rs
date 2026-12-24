//! Only trusted embedded DDL. Sections are delimited by -- plugin NAME.
use auth_core::Registry;
pub fn strict(p: &Registry) -> bool {
    ["admin", "username", "organization"]
        .iter()
        .all(|k| p.has(k))
}
fn enabled(p: &Registry, tag: &str) -> bool {
    match tag {
        "strict" => strict(p),
        "teams" => p.teams(),
        "core" => true,
        _ => p.has(tag),
    }
}
fn compile(p: &Registry, sql: &str) -> String {
    let mut active = true;
    let mut out = String::new();
    for line in sql.lines() {
        if let Some(tag) = line.strip_prefix("-- plugin ") {
            active = enabled(p, tag);
            continue;
        }
        let (line, requires) = line.split_once(" -- requires ").unwrap_or((line, "core"));
        if active && enabled(p, requires) {
            out.push_str(line);
            out.push('\n')
        }
    }
    out.replace(",\n);", "\n);")
}
pub fn batches(p: &Registry) -> Vec<String> {
    let mut out = vec![
        compile(p, include_str!("core.sql")),
        compile(p, include_str!("session.sql")),
    ];
    if p.stores_last_login() {
        out.push(super::LAST_LOGIN_COLUMN.into());
    }
    if p.has("organization") {
        out.push(compile(
            p,
            include_str!("../plugins/organization/models.sql"),
        ))
    }
    out.push(compile(
        p,
        concat!(
            include_str!("../plugins/organization/teams.sql"),
            include_str!("../plugins/organization/team-triggers.sql")
        ),
    ));
    if strict(p) {
        let factor = if p.has("two-factor") {
            ""
        } else {
            ",0 AS twoFactorEnabled"
        };
        out.push(format!(
            "CREATE VIEW auth_user AS SELECT rowid AS rowid,*{factor} FROM user;"
        ));
        for sql in [
            include_str!("factors.sql"),
            include_str!("state.sql"),
            &super::selection::sqlite(p),
            concat!(
                include_str!("passkey.sql"),
                include_str!("session-triggers.sql")
            ),
            include_str!("guards.sql"),
            include_str!("identity.sql"),
        ] {
            out.push(compile(p, sql))
        }
    }
    super::protocol::extend(&mut out, p, false);
    out.retain(|v| !v.trim().is_empty());
    out
}

// Older standalone Teams-only profiles predate the count triggers. Keep
// their schema fingerprint stable and install only the two missing guards.
pub(super) fn count_guards(p: &Registry) -> Option<String> {
    if strict(p) || !p.teams() {
        return None;
    }
    let sql = compile(p, include_str!("state.sql"));
    Some(sql.replace(
        "CREATE TRIGGER count_team_",
        "CREATE TRIGGER IF NOT EXISTS count_team_",
    ))
}

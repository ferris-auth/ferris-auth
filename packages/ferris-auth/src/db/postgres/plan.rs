//! Fresh standalone PostgreSQL only. The caller validates the profile,
//! runs these statements atomically and owns the auth_schema marker.
use auth_core::Registry;

fn strict(p: &Registry) -> bool {
    ["admin", "username", "organization"]
        .iter()
        .all(|id| p.has(id))
}

fn enabled(p: &Registry, tag: &str) -> bool {
    match tag {
        "strict" => strict(p),
        "teams" => p.teams(),
        "no-factor" => !p.has("two-factor"),
        _ => p.has(tag),
    }
}

// A prepared statement may contain one command. Never split PL/pgSQL
// bodies on semicolons. Only compile embedded, trusted source text.
fn append(out: &mut Vec<String>, p: &Registry, ddl: &str) {
    for block in ddl.split("\n-- next\n") {
        let mut stmt = String::new();
        for line in block.lines() {
            let line = match line.split_once(" -- requires ") {
                Some((s, tag)) if enabled(p, tag) => s,
                Some(_) => continue,
                None => line,
            };
            stmt.push_str(line);
            stmt.push('\n');
        }
        if !stmt.trim().is_empty() {
            out.push(stmt);
        }
    }
}

pub fn batches(p: &Registry) -> Vec<String> {
    let workspace=crate::auth::schema::selection::postgres(p);
    let mut out = Vec::new();
    let mut add = |sql| append(&mut out, p, sql);
    add(include_str!("core.sql"));
    if p.stores_last_login() {
        add(super::super::LAST_LOGIN_COLUMN);
    }
    if p.has("organization") {
        add(include_str!("organization.sql"));
    }
    if p.teams() {
        add(include_str!("teams.sql"));
    }
    if strict(p) {
        add(include_str!("people.sql"));
        if p.has("two-factor") {
            add(include_str!("factors.sql"));
        }
        if p.has("passkey") {
            add(include_str!("passkeys.sql"));
        }
        add(&workspace);
        if p.has("api-key") {
            add(include_str!("keys.sql"));
            add(include_str!("scope.sql"));
        }
        add(include_str!("revoke.sql"));
    }
    super::super::protocol::extend(&mut out, p, true);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use auth_core::{KeyConfig, Plugin::*};

    #[test]
    fn profile_controls_relations_and_guards() {
        let mut p = Registry::default();
        let base = batches(&p).join("\n");
        assert!(!base.contains("human_member"));
        assert!(!base.contains("activeOrganizationId"));
        assert!(!base.contains("auth_schema"));

        for plugin in [Admin, Username, Organization { teams: false }] {
            p.register(plugin).unwrap();
        }
        let small = batches(&p).join("\n");
        assert!(small.contains("false AS \"twoFactorEnabled\""));
        assert!(small.contains("CREATE VIEW eligible_session"));
        for absent in ["factor_session", "activeTeamId", "passkey", "apikey"] {
            assert!(!small.contains(absent));
        }

        for plugin in [TwoFactor, Passkey, ApiKey(vec![KeyConfig::User])] {
            p.register(plugin).unwrap();
        }
        let full = batches(&p);
        assert!(
            full.iter()
                .all(|s| s.ends_with(";\n") && !s.contains("-- requires "))
        );
        let text = full.join("\n");
        assert!(text.contains("CREATE TABLE factor_session"));
        assert!(text.contains("CREATE TRIGGER scope_binding"));
        assert!(!text.contains("false AS \"twoFactorEnabled\""));
        assert!(!text.contains("phone_otp"));
    }
}

//! Opt-in standalone eligibility. Keep the legacy DDL byte-identical when disabled.
use auth_core::Registry;
const SCOPED: &str = include_str!("team-eligibility.sql");

fn scoped(ddl: &str, marker: &str) -> String {
    let (before, after) = ddl.split_once(marker).expect("team predicate missing");
    format!("{before}{SCOPED}{after}")
}

pub(crate) fn sqlite(p: &Registry) -> String {
    let base = include_str!("workspace.sql");
    if !p.active_teams() {
        return base.to_owned();
    }
    let mut ddl = scoped(base, " AND s.activeTeamId IS NULL -- requires teams");
    ddl.push_str(include_str!("active-team.sql"));
    ddl
}

#[cfg(feature = "postgres")]
pub(crate) fn postgres(p: &Registry) -> String {
    let base = include_str!("postgres/workspace.sql");
    if !p.active_teams() {
        return base.to_owned();
    }
    let mut ddl = scoped(base, r#" AND s."activeTeamId" IS NULL -- requires teams"#);
    ddl.push_str("-- next\n");
    ddl.push_str(include_str!("postgres/active-team.sql"));
    ddl
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn active_team_preserves_default_workspace() {
        let mut registry = Registry::default();
        registry.register(crate::plugins::organization(true)).unwrap();
        assert_eq!(sqlite(&registry), include_str!("workspace.sql"));
        #[cfg(feature = "postgres")]
        assert_eq!(postgres(&registry), include_str!("postgres/workspace.sql"));
    }
}

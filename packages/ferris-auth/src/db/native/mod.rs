//! Native 1.7.32 SQLite DDL for one explicit plugin profile.
//! Hosts provide the installation marker and membership/session views.
use super::*;
pub(super) mod policy;
mod unselected;
mod build;

pub const TABLES: &str = concat!(
    include_str!("native-core.sql"),
    include_str!("native-plugins.sql"),
    include_str!("native-indexes.sql"),
);

/// No transaction statements. Run inside the host's guarded, empty-database
/// installer and supply its workspace views before accepting any writes.
pub fn batches() -> Vec<String> {
    profile(false)
}

fn profile(nullable_team_date: bool) -> Vec<String> {
    let mut sql = vec![
        TABLES.to_owned(),
        include_str!("state.sql").to_owned(),
        include_str!("../../plugins/organization/team-triggers.sql").to_owned(),
        include_str!("../session-triggers.sql").to_owned(),
        include_str!("../guards.sql").to_owned(),
        include_str!("../identity.sql").to_owned(),
        concat!(
            include_str!("names.sql"),
            include_str!("restrict-inviter.sql"),
            include_str!("extra.sql")
        ).to_owned(),
    ];
    sql.push(policy::rules(nullable_team_date).concat());
    sql
}

/// Append the selected protocol tables to a host-owned native profile.
pub fn protocol_batches(p: &auth_core::Registry) -> Vec<String> {
    let mut out = Vec::new();
    super::protocol::extend(&mut out, p, false);
    out
}

fn standalone_batches(p: &Registry, nullable_team_date: bool) -> Vec<String> {
    let mut sql = profile(nullable_team_date);
    if p.stores_last_login() {
        sql.push(super::LAST_LOGIN_COLUMN.into());
    }
    super::protocol::extend(&mut sql, p, false);
    sql.push(include_str!("auth-user.sql").to_owned());
    sql.push(super::selection::sqlite(p));
    sql
}

/// Decode the hex representation of an encrypted envelope. This does
/// not authenticate or decrypt it. Callers must still use their keyring.
pub fn ciphertext(value: &str) -> Option<Vec<u8>> {
    if value.is_empty() || value.len() % 2 != 0 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..value.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&value[i..i + 2], 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::ciphertext;

    #[test]
    fn decodes_only_nonempty_ascii_hex_envelopes() {
        assert_eq!(ciphertext("00aF8E"), Some(vec![0, 175, 142]));
        for malformed in ["", "0", "+1", "aa+f", "-1", " a", "abGG", "é", "０"] {
            assert_eq!(ciphertext(malformed), None, "{malformed:?}");
        }
    }
}

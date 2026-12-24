//! Native 1.7.32 SQLite DDL for one explicit plugin profile.
//! Hosts provide the installation marker and membership/session views.
use super::*;
pub(super) mod policy;

pub const TABLES: &str = concat!(
    include_str!("native-core.sql"),
    include_str!("native-plugins.sql"),
    include_str!("native-indexes.sql"),
);

/// No transaction statements. Run inside the host's guarded, empty-database
/// installer and supply its workspace views before accepting any writes.
pub fn batches() -> Vec<String> {
    profile(false, false)
}

/// For a fresh host-managed installation following native optional dates
/// and inviter deletion. The host must enforce cascading child cleanup
/// when the connection cannot guarantee enabled foreign keys.
pub fn host_batches() -> Vec<String> {
    profile(true, true)
}

/// Append the selected protocol tables to a host-owned native profile.
pub fn protocol_batches(p: &auth_core::Registry) -> Vec<String> {
    let mut out = Vec::new();
    super::protocol::extend(&mut out, p, false);
    out
}

fn profile(host: bool, nullable_team_date: bool) -> Vec<String> {
    let mut sql = vec![
        TABLES.to_owned(),
        include_str!("state.sql").to_owned(),
        include_str!("../../plugins/organization/team-triggers.sql").to_owned(),
        include_str!("../session-triggers.sql").to_owned(),
        include_str!("../guards.sql").to_owned(),
        include_str!("../identity.sql").to_owned(),
        if host {
            concat!(include_str!("host-names.sql"), include_str!("extra.sql"))
        } else {
            concat!(
                include_str!("names.sql"),
                include_str!("restrict-inviter.sql"),
                include_str!("extra.sql")
            )
        }
        .to_owned(),
    ];
    sql.push(policy::rules(host, nullable_team_date).concat());
    sql
}

impl crate::Builder {
    /// Install or reopen only the native, full interactive SQLite profile.
    /// An existing schema with another fingerprint is never converted.
    pub async fn build_native_sqlite(
        self,
        db: std::sync::Arc<Database>,
        config: crate::Config,
    ) -> io::Result<axum::Router> {
        self.validate(&config)?;
        let protocol = self.protocol(crate::storage::local(db.clone()), &config.origin)?;
        let (p, adapter) = self.into_parts();
        if !plan::strict(&p)
            || !p.teams()
            || !["two-factor", "passkey", "api-key"]
                .iter()
                .all(|id| p.has(id))
        {
            return Err(io::Error::other(
                "Native SQLite requires the full interactive profile",
            ));
        }
        let sql = standalone_batches(&p, true);
        let legacy = standalone_batches(&p, false);
        let router = crate::auth::router(crate::storage::local(db.clone()), config, p, adapter)?;
        let dates = super::install_batches(&db, sql, legacy, adapter, None).await?;
        Ok(router.layer(axum::Extension(dates)).merge(protocol))
    }
}

fn standalone_batches(p: &Registry, nullable_team_date: bool) -> Vec<String> {
    let mut sql = profile(false, nullable_team_date);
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
    if value.is_empty() || value.len() % 2 != 0 || !value.is_ascii() {
        return None;
    }
    (0..value.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&value[i..i + 2], 16).ok())
        .collect()
}

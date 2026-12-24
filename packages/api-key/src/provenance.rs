//! Optional schema fragment for standalone manual-disable provenance.
//!
//! Install only in a fresh standalone schema. The runtime must check the
//! recognized schema capability and the current owner before using it.
pub const SQLITE: &str = include_str!("provenance/sqlite.sql");

/// Separate statements at the same boundary used by the PostgreSQL installer.
pub const POSTGRES: &str = include_str!("provenance/postgres.sql");

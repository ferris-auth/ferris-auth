//! Optional schema fragment for standalone manual-disable provenance.
//!
//! Install only in a recognized standalone schema. No runtime route uses
//! this fragment until the schema capability and owner checks are wired.
pub const SQLITE: &str = include_str!("provenance/sqlite.sql");

/// Separate statements at the same boundary used by the PostgreSQL installer.
pub const POSTGRES: &str = include_str!("provenance/postgres.sql");

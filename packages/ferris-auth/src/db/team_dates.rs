//! Default-team dates reflect the recognized standalone storage layout.
use super::schema_marker;
use std::io;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TeamDates {
    #[default]
    Legacy,
    Nullable,
}

pub(super) struct SchemaVersions {
    pub fresh: String,
    legacy: String,
}

pub(super) fn unknown() -> io::Error {
    io::Error::other("Incompatible plugin schema")
}

impl SchemaVersions {
    pub fn new(fresh: &[String], legacy: &[String]) -> Self {
        Self {
            fresh: schema_marker(fresh),
            legacy: schema_marker(legacy),
        }
    }

    pub fn dates(&self, marker: &str) -> io::Result<TeamDates> {
        if marker == self.legacy {
            Ok(TeamDates::Legacy)
        } else if marker == self.fresh {
            Ok(TeamDates::Nullable)
        } else {
            Err(unknown())
        }
    }
}

fn team_column(batches: &[String], required: &str, nullable: &str) -> Vec<String> {
    batches
        .iter()
        .map(|batch| {
            if batch.starts_with("CREATE TABLE team(") || batch.starts_with("CREATE TABLE team (") {
                batch.replacen(required, nullable, 1)
            } else {
                batch.clone()
            }
        })
        .collect()
}

pub(super) fn nullable_sqlite(batches: &[String]) -> Vec<String> {
    team_column(batches, "updatedAt INTEGER NOT NULL,", "updatedAt INTEGER,")
}

#[cfg(feature = "postgres")]
pub(super) fn nullable_postgres(batches: &[String]) -> Vec<String> {
    team_column(
        batches,
        "\"updatedAt\" bigint NOT NULL,",
        "\"updatedAt\" bigint,",
    )
}

#[cfg(test)]
mod tests;

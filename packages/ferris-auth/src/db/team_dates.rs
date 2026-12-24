//! Default-team dates reflect the recognized standalone storage layout.
use super::schema_marker;
use std::io;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TeamDates {
    #[default]
    Legacy,
    Nullable,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StandaloneSchema {
    pub dates: TeamDates,
    pub manual_key_disable: bool,
    pub unselected: bool,
    pub advisory_team: bool,
}

pub(super) struct SchemaVersions {
    pub fresh: String,
    legacy: String,
    previous: Option<String>,
    unselected: Option<String>,
    advisory_team: Option<String>,
}

pub(super) fn unknown() -> io::Error {
    io::Error::other("Incompatible plugin schema")
}

impl SchemaVersions {
    pub fn new(fresh: &[String], legacy: &[String]) -> Self {
        Self {
            fresh: schema_marker(fresh),
            legacy: schema_marker(legacy),
            previous: None,
            unselected: None,
            advisory_team: None,
        }
    }

    pub fn install_plan(
        mut fresh: Vec<String>,
        legacy: &[String],
        extension: impl IntoIterator<Item = String>,
    ) -> (Self, Vec<String>) {
        let mut versions = Self::new(&fresh, legacy);
        let count = fresh.len();
        fresh.extend(extension);
        if count != fresh.len() {
            versions.previous = Some(versions.fresh);
            versions.fresh = schema_marker(&fresh);
        }
        (versions, fresh)
    }

    pub fn append_unselected(&mut self, batches: &mut Vec<String>, ddl: String) {
        batches.push(ddl);
        let marker = schema_marker(batches);
        self.unselected = Some(std::mem::replace(&mut self.fresh, marker));
    }

    pub fn append_advisory_team(&mut self, batches: &mut Vec<String>, ddl: String) {
        batches.push(ddl);
        let marker = schema_marker(batches);
        self.advisory_team = Some(std::mem::replace(&mut self.fresh, marker));
    }

    pub fn capability(&self, marker: &str) -> io::Result<StandaloneSchema> {
        let fresh = marker == self.fresh;
        let nullable = self.advisory_team.as_deref() == Some(marker);
        Ok(StandaloneSchema {
            dates: self.dates(marker)?,
            manual_key_disable: self.previous.is_some()
                && (fresh || nullable || self.unselected.as_deref() == Some(marker)),
            unselected: self.unselected.is_some() && (fresh || nullable),
            advisory_team: self.advisory_team.is_some() && fresh,
        })
    }

    pub fn dates(&self, marker: &str) -> io::Result<TeamDates> {
        if marker == self.legacy {
            Ok(TeamDates::Legacy)
        } else if marker == self.fresh
            || self.previous.as_deref() == Some(marker)
            || self.unselected.as_deref() == Some(marker)
            || self.advisory_team.as_deref() == Some(marker)
        {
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

#[cfg(test)]
mod selection_markers;

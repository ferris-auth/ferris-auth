use super::{Row, User};

pub(super) fn read_user(row: &Row, offset: i32) -> libsql::Result<User> {
    Ok(User {
        created_at: timestamp(row.get(offset + 8)?),
        updated_at: timestamp(row.get(offset + 9)?),
        image: row.get(offset + 10)?,
        banned: row.get::<i64>(offset + 11)? != 0,
        ban_reason: row.get(offset + 12)?,
        ban_expires: row.get::<Option<i64>>(offset + 13)?.map(timestamp),
        id: row.get(offset)?,
        name: row.get(offset + 1)?,
        email: row.get(offset + 2)?,
        email_verified: row.get::<i64>(offset + 3)? != 0,
        role: row.get(offset + 4)?,
        username: row.get(offset + 5)?,
        two_factor_enabled: row.get::<i64>(offset + 6)? != 0,
        display_username: row.get(offset + 7)?,
    })
}
pub(super) fn timestamp(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .expect("valid database date")
        .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}
pub(super) fn date<S: serde::Serializer>(ms: &i64, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&timestamp(*ms))
}

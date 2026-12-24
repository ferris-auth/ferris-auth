//! The two allowed phone-number operations. No public router or issuer.
use crate::adapters::{Adapter, Operation};
use crate::storage::{Connection, Source};
use auth_core::storage::phone::Op;
#[cfg(test)]
use libsql::params;
use ring::hmac;
use std::net::IpAddr;
use uuid::Uuid;

mod rate;
mod send;
#[cfg(test)]
mod tests;
mod verify;
pub mod wire;

pub const SCHEMA: &str = include_str!("schema.sql");
pub struct Phone {
    key: hmac::Key,
    adapter: Adapter,
}
#[derive(Debug, PartialEq)]
pub enum Error {
    InvalidNumber,
    BadBody,
    Forbidden,
    Limited,
    Missing,
    Expired,
    Invalid,
    Unavailable,
}
impl From<libsql::Error> for Error {
    fn from(_: libsql::Error) -> Self {
        Self::Unavailable
    }
}
type Result<T> = std::result::Result<T, Error>;
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SendBody {
    pub phone_number: String,
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VerifyBody {
    pub phone_number: String,
    pub code: String,
}

impl Phone {
    pub fn with_adapter(mut self, adapter: Adapter) -> Self {
        self.adapter = adapter;
        self
    }
    // Pass a dedicated, stable, high-entropy key supplied by the host.
    pub fn new(key: &[u8; 32]) -> Result<Self> {
        if *key == [0; 32] {
            return Err(Error::Unavailable);
        }
        Ok(Self {
            key: hmac::Key::new(hmac::HMAC_SHA256, key),
            adapter: Adapter::default(),
        })
    }
}
fn valid(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 12
        && s.starts_with("+1")
        && b[2..].iter().all(u8::is_ascii_digit)
        && b[2] >= b'2'
        && b[5] >= b'2'
}
async fn eligible(adapter: Adapter, c: &Connection, n: &str) -> Result<Option<String>> {
    let mut rows = adapter.query(c, Operation::Phone(Op::Eligible(n))).await?;
    let Some(row) = rows.next().await? else {
        return Ok(None);
    };
    let id: String = row.get(0)?;
    let uuid = Uuid::parse_str(&id).map_err(|_| Error::Forbidden)?;
    if uuid.get_version_num() != 7
        || uuid.get_variant() != uuid::Variant::RFC4122
        || uuid.to_string() != id
    {
        return Err(Error::Forbidden);
    }
    Ok(Some(id))
}
async fn begin(c: &Connection) -> Result<crate::storage::Transaction> {
    Ok(
        c.transaction_with_behavior(libsql::TransactionBehavior::Immediate)
            .await?,
    )
}
async fn now(adapter: Adapter, c: &Connection) -> Result<i64> {
    let mut rows = adapter.query(c, Operation::Phone(Op::Now)).await?;
    Ok(rows.next().await?.ok_or(Error::Unavailable)?.get(0)?)
}
pub fn phone_number() -> auth_core::Plugin {
    auth_core::Plugin::PhoneNumber
}

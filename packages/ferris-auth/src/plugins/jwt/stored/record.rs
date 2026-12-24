use super::*;
use crate::secrets::Store;
use zeroize::Zeroizing;

pub(super) const PREFIX: &str = "ferris:session:v1:";
pub(super) struct Record {
    pub key: Key,
    pub retired: bool,
    pub created: i64,
    pub expires: Option<i64>,
    seed: Zeroizing<Vec<u8>>,
}

impl StoredJwt {
    fn binding(&self, id: &str, created: i64, expires: Option<i64>, retired: bool) -> String {
        serde_json::json!([
            id,
            created,
            expires,
            retired,
            self.options.issuer,
            self.options.audience
        ])
        .to_string()
    }

    pub(super) fn open(&self, r: &crate::storage::Row) -> Option<Record> {
        let id: String = r.get(0).ok()?;
        let public: String = r.get(1).ok()?;
        let encrypted: String = r.get(2).ok()?;
        let created: i64 = r.get(3).ok()?;
        let expires: Option<i64> = r.get(4).ok()?;
        if r.get::<String>(5).ok()? != "EdDSA" || r.get::<String>(6).ok()? != "Ed25519" {
            return None;
        }
        let (role, body) = encrypted.strip_prefix(PREFIX)?.split_once(':')?;
        let retired = match role {
            "active" => false,
            "retired" if expires.is_some() => true,
            _ => return None,
        };
        let binding = self.binding(&id, created, expires, retired);
        let seed = self.ring.open(Store::Jwt, &binding, body.as_bytes()).ok()?;
        let key = Key::from_seed(&id, seed.as_slice().try_into().ok()?)?;
        if key.jwk.to_string() != public {
            return None;
        }
        Some(Record {
            key,
            created,
            retired,
            expires,
            seed,
        })
    }

    pub(super) fn seal(&self, row: &Record) -> Option<String> {
        let binding = self.binding(&row.key.id, row.created, row.expires, row.retired);
        let sealed = self.ring.seal(Store::Jwt, &binding, &row.seed).ok()?;
        let role = if row.retired { "retired" } else { "active" };
        Some(format!(
            "{PREFIX}{role}:{}",
            String::from_utf8(sealed).ok()?
        ))
    }

    pub(super) fn fresh(&self, t: i64) -> Option<Record> {
        let mut seed = Zeroizing::new(vec![0u8; 32]);
        getrandom::fill(&mut seed).ok()?;
        let key = Key::from_seed(
            &uuid::Uuid::now_v7().to_string(),
            seed.as_slice().try_into().ok()?,
        )?;
        Some(Record {
            key,
            created: t,
            retired: false,
            expires: self.options.rotation.map(|s| t + i64::from(s) * 1000),
            seed,
        })
    }
}

use std::{collections::HashMap, io};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use zeroize::Zeroizing;

use super::Keyring;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct KeyringConfig<'a> {
    pub(super) active: &'a str,
    #[serde(borrow)]
    pub(super) keys: Vec<KeyConfig<'a>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct KeyConfig<'a> {
    pub(super) id: &'a str,
    pub(super) key: &'a str,
}

impl Keyring {
    pub(crate) fn from_json(config: &str) -> io::Result<Self> {
        let config = serde_json::from_str(config)
            .map_err(|_| io::Error::other("keyring contains an invalid keyring"))?;
        Self::from_config(config)
    }

    pub(super) fn from_config(config: KeyringConfig<'_>) -> io::Result<Self> {
        let mut keys = HashMap::new();
        for entry in config.keys {
            if entry.id.is_empty()
                || entry.id.len() > 64
                || !entry
                    .id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
            {
                return Err(io::Error::other("invalid encryption key ID"));
            }
            let decoded = Zeroizing::new(
                URL_SAFE_NO_PAD
                    .decode(entry.key)
                    .map_err(|_| io::Error::other("encryption keys must be unpadded base64url"))?,
            );
            let mut key = Zeroizing::new([0; 32]);
            if decoded.len() != key.len() {
                return Err(io::Error::other("encryption keys must be 32 bytes"));
            }
            key.copy_from_slice(&decoded);
            if keys.insert(entry.id.to_owned(), key).is_some() {
                return Err(io::Error::other("duplicate encryption key ID"));
            }
        }
        if !keys.contains_key(config.active) {
            return Err(io::Error::other("active encryption key is missing"));
        }
        Ok(Self {
            context: "auth-credential",
            active: config.active.to_owned(),
            keys,
        })
    }
}

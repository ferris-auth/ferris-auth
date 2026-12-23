use std::{collections::HashMap, io};

use zeroize::Zeroizing;

mod config;
mod credential;
pub(crate) enum Store {
    Totp,
}
impl Store {
    fn purpose(&self) -> &str {
        "totp-seed"
    }
}

pub(crate) struct Keyring {
    pub(crate) context: &'static str,
    active: String,
    keys: HashMap<String, Zeroizing<[u8; 32]>>,
}

impl Keyring {
    pub(crate) fn seal(&self, kind: Store, id: &str, value: &[u8]) -> io::Result<Vec<u8>> {
        let encrypted = self.encrypt(kind.purpose(), id, value)?;
        serde_json::to_vec(&encrypted).map_err(io::Error::other)
    }

    pub(crate) fn open(
        &self,
        kind: Store,
        id: &str,
        value: &[u8],
    ) -> io::Result<Zeroizing<Vec<u8>>> {
        let encrypted = serde_json::from_slice(value).map_err(io::Error::other)?;
        self.decrypt(kind.purpose(), id, &encrypted)
    }
}

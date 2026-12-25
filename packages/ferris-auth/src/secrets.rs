use std::{collections::HashMap, io};

use zeroize::Zeroizing;

mod config;
mod credential;
pub(crate) enum Store {
    Totp,
    #[cfg(feature = "sea-orm")]
    Jwt,
    Recovery,
}
impl Store {
    fn purpose(&self) -> &str {
        match self {
            Self::Totp => "totp-seed",
            #[cfg(feature = "sea-orm")]
            Self::Jwt => "session-jwt-seed",
            Self::Recovery => "two-factor-recovery",
        }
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

#[test]
fn read_existing_totp_after_rotation() {
    // Synthetic v1 record generated with chacha20poly1305 0.10.1.
    let config = serde_json::json!({
        "active":"new",
        "keys":[{"id":"new","key":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"},
                {"id":"old","key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"}]
    });
    let keys = Keyring::from_json(&config.to_string()).unwrap();
    let old = serde_json::json!({
        "version":1,"key_id":"old","nonce":vec![1u8;24],
        "ciphertext":[215,29,123,57,188,158,136,206,84,244,103,236,151,90,162,138,150,38,15,241,3,107,179]
    });
    let old = serde_json::to_vec(&old).unwrap();
    let value = keys.open(Store::Totp, "row", &old).unwrap();
    assert_eq!(&value[..], b"fixture");
    assert!(keys.open(Store::Totp, "other", &old).is_err());
    let new = keys.seal(Store::Totp, "row", &value).unwrap();
    assert_eq!(keys.open(Store::Totp, "row", &new).unwrap(), value);
}

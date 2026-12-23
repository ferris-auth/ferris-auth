use std::io;

use chacha20poly1305::{
    Key, XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, OsRng, Payload, rand_core::RngCore},
};
use zeroize::Zeroizing;

use super::Keyring;

const FORMAT_VERSION: u8 = 1;

#[derive(serde::Deserialize, serde::Serialize)]
pub(super) struct EncryptedCredential {
    version: u8,
    pub(super) key_id: String,
    nonce: [u8; 24],
    pub(super) ciphertext: Vec<u8>,
}

impl Keyring {
    pub(super) fn encrypt(
        &self,
        kind: &str,
        record_id: &str,
        plaintext: &[u8],
    ) -> io::Result<EncryptedCredential> {
        let key = &self.keys[&self.active];
        let cipher = XChaCha20Poly1305::new(Key::from_slice(&key[..]));
        let mut nonce = [0; 24];
        OsRng
            .try_fill_bytes(&mut nonce)
            .map_err(|_| io::Error::other("could not generate an encryption nonce"))?;
        let aad = associated_data(self.context, &self.active, kind, record_id)?;
        let ciphertext = cipher
            .encrypt(
                XNonce::from_slice(&nonce),
                Payload {
                    msg: plaintext,
                    aad: &aad,
                },
            )
            .map_err(|_| io::Error::other("credential encryption failed"))?;
        Ok(EncryptedCredential {
            version: FORMAT_VERSION,
            key_id: self.active.clone(),
            nonce,
            ciphertext,
        })
    }

    pub(super) fn decrypt(
        &self,
        kind: &str,
        record_id: &str,
        credential: &EncryptedCredential,
    ) -> io::Result<Zeroizing<Vec<u8>>> {
        if credential.version != FORMAT_VERSION {
            return Err(io::Error::other("unsupported credential encryption format"));
        }
        let key = self
            .keys
            .get(&credential.key_id)
            .ok_or_else(|| io::Error::other("credential encryption key is unavailable"))?;
        let cipher = XChaCha20Poly1305::new(Key::from_slice(&key[..]));
        let aad = associated_data(self.context, &credential.key_id, kind, record_id)?;
        cipher
            .decrypt(
                XNonce::from_slice(&credential.nonce),
                Payload {
                    msg: &credential.ciphertext,
                    aad: &aad,
                },
            )
            .map(Zeroizing::new)
            .map_err(|_| io::Error::other("credential decryption failed"))
    }
}

fn associated_data(
    context: &str,
    key_id: &str,
    kind: &str,
    record_id: &str,
) -> io::Result<Vec<u8>> {
    serde_json::to_vec(&(context, FORMAT_VERSION, key_id, kind, record_id))
        .map_err(|_| io::Error::other("invalid credential context"))
}

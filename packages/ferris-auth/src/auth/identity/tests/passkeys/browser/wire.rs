//! SoftPasskey normally serializes a URL with a trailing slash. Use the
//! library's proxy interface to sign browser-formatted client data instead.
use super::*;
use sha2::{Digest, Sha256};
use webauthn_authenticator_rs::AuthenticatorBackendHashedClientData;
use webauthn_rs::prelude::{CreationChallengeResponse, RequestChallengeResponse};

fn client(kind: &str, opts: &Value) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "origin":ORIGIN,"challenge":opts["challenge"],"type":kind,"crossOrigin":false
    }))
    .unwrap()
}

pub(super) fn register(key: &mut SoftPasskey, opts: &Value) -> Value {
    assert_eq!(opts["rp"]["id"], "console.example.test");
    let data = client("webauthn.create", opts);
    let req: CreationChallengeResponse = serde_json::from_value(json!({"publicKey":opts})).unwrap();
    let mut reg = key
        .perform_register(Sha256::digest(&data).to_vec(), req.public_key, 60000)
        .unwrap();
    reg.response.client_data_json = data;
    let mut proof = json!({"response":reg,"name":"  Desk  "});
    proof["response"]["response"]["transports"] = json!(["usb", "nfc"]);
    proof
}

pub(super) fn authenticate(key: &mut SoftPasskey, opts: &Value, handle: &Value) -> Value {
    assert_eq!(opts["rpId"], "console.example.test");
    let data = client("webauthn.get", opts);
    let req: RequestChallengeResponse = serde_json::from_value(json!({"publicKey":opts})).unwrap();
    let mut signed = key
        .perform_auth(Sha256::digest(&data).to_vec(), req.public_key, 60000)
        .unwrap();
    signed.response.client_data_json = data;
    let mut proof = json!({"response":signed});
    proof["response"]["response"]["userHandle"] = handle.clone();
    proof
}

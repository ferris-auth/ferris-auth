use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_cbor_2::Value::{self as Cbor, Bytes, Integer, Map};

// Only expose public COSE parameters obtained from the verified credential.
// Never serialize the WebAuthn record or copy arbitrary input into publicKey.
pub(super) fn public(key: &Passkey) -> AuthResult<String> {
    let cose = key.get_public_key();
    let mut fields = vec![(Integer(3), Integer(cose.type_ as i128))];
    match &cose.key {
        COSEKeyType::EC_EC2(ec) => fields.extend([
            (Integer(1), Integer(2)),
            (Integer(-1), Integer(ec.curve.clone() as i128)),
            (Integer(-2), Bytes(ec.x.clone())),
            (Integer(-3), Bytes(ec.y.clone())),
        ]),
        COSEKeyType::RSA(rsa) => fields.extend([
            (Integer(1), Integer(3)),
            (Integer(-1), Bytes(rsa.n.clone())),
            (Integer(-2), Bytes(rsa.e.to_vec())),
        ]),
        COSEKeyType::EC_OKP(ec) => fields.extend([
            (Integer(1), Integer(1)),
            (Integer(-1), Integer(ec.curve.clone() as i128)),
            (Integer(-2), Bytes(ec.x.clone())),
        ]),
    }
    let encoded = serde_cbor_2::to_vec(&Map(fields.into_iter().collect())).map_err(unavailable)?;
    Ok(STANDARD.encode(encoded))
}

#[derive(Deserialize)]
struct Attestation {
    #[serde(rename = "authData")]
    auth_data: Cbor,
}

// After successful registration, read the AAGUID from the fixed offset in
// verified authenticator data (WebAuthn §6.1). This is display metadata only.
pub(super) fn aaguid(reg: &RegisterPublicKeyCredential) -> AuthResult<String> {
    let data: Attestation =
        serde_cbor_2::from_slice(&reg.response.attestation_object).map_err(|_| bad())?;
    let Bytes(data) = data.auth_data else {
        return Err(bad());
    };
    let bytes = data.get(37..53).ok_or_else(bad)?;
    Ok(Uuid::from_slice(bytes).map_err(|_| bad())?.to_string())
}

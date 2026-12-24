use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use ed25519_dalek::{SigningKey, pkcs8::EncodePrivateKey};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde_json::{Value, json};
use zeroize::Zeroizing;

pub(crate) struct Key {
    pub id: String,
    pub jwk: Value,
    secret: Zeroizing<Vec<u8>>,
    pub(super) public: DecodingKey,
}

impl Key {
    pub fn from_seed(id: &str, seed: &[u8; 32]) -> Option<Self> {
        if uuid::Uuid::parse_str(id).ok()?.get_version_num() != 7 || seed == &[0; 32] {
            return None;
        }
        let key = SigningKey::from_bytes(seed);
        let bytes = key.verifying_key().to_bytes();
        let secret = Zeroizing::new(key.to_pkcs8_der().ok()?.as_bytes().to_vec());
        Some(Self {
            id: id.to_owned(),
            jwk: json!({"kid":id,"alg":"EdDSA","kty":"OKP","crv":"Ed25519","x":B64.encode(bytes)}),
            secret,
            public: DecodingKey::from_ed_der(&bytes),
        })
    }
    pub fn issue(&self, typ: &str, payload: &Value) -> Option<String> {
        self.encode(Some(typ), payload)
    }
    pub(super) fn session(&self, payload: &Value) -> Option<String> {
        self.encode(None, payload)
    }
    fn encode(&self, typ: Option<&str>, payload: &Value) -> Option<String> {
        let mut h = Header::new(Algorithm::EdDSA);
        h.typ = typ.map(str::to_owned);
        h.kid = Some(self.id.clone());
        jsonwebtoken::encode(&h, payload, &EncodingKey::from_ed_der(&self.secret)).ok()
    }
    pub fn verify(&self, token: &str, typ: &str, issuer: &str, audience: &str) -> Option<Value> {
        if token.len() > 4096 {
            return None;
        }
        let mut v = Validation::new(Algorithm::EdDSA);
        v.leeway = 0;
        v.set_required_spec_claims(&["exp", "sub", "iss", "aud"]);
        v.set_issuer(&[issuer]);
        v.set_audience(&[audience]);
        v.validate_nbf = true;
        let signed = jsonwebtoken::decode::<Value>(token, &self.public, &v).ok()?;
        let c = signed.claims;
        let iat = c.get("iat")?.as_i64()?;
        if signed.header.typ.as_deref() != Some(typ)
            || signed.header.kid.as_deref() != Some(&self.id)
            || c["aud"] != audience
            || c["iss"] != issuer
            || iat > crate::auth::now_millis() / 1000
            || iat.checked_add(300)? != c["exp"].as_i64()?
            || c["jti"].as_str()?.is_empty()
        {
            return None;
        }
        Some(c)
    }
}

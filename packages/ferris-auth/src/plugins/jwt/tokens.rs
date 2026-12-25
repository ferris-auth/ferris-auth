use super::{Jwt, lifecycle::now};
use jsonwebtoken::{Algorithm, Validation, decode, decode_header};
use serde_json::{Value, json};

impl Jwt {
    fn dates(&self, payload: &Value) -> Option<()> {
        let t = now();
        let exp = payload.get("exp")?.as_i64()?;
        let iat = payload.get("iat").map_or(Some(t), Value::as_i64)?;
        if exp <= t || iat > t || exp > iat.checked_add(i64::from(self.options.lifetime))? {
            return None;
        }
        if let Some(nbf) = payload.get("nbf") {
            if nbf.as_i64()? >= exp {
                return None;
            }
        }
        Some(())
    }

    /// Server-only. Supply trusted application claims, never an inbound request body.
    pub fn sign_jwt(&self, mut payload: Value) -> Option<String> {
        let claims = payload.as_object_mut()?;
        for key in ["exp", "iss", "aud"] {
            if claims.get(key).is_some_and(Value::is_null) {
                claims.remove(key);
            }
        }
        let iat = claims
            .get("iat")
            .map_or_else(|| Some(now()), Value::as_i64)?;
        claims
            .entry("exp")
            .or_insert(json!(iat.checked_add(i64::from(self.options.lifetime))?));
        claims.entry("iss").or_insert(json!(self.options.issuer));
        claims.entry("aud").or_insert(json!(self.options.audience));
        self.dates(&payload)?;
        let token = self.current(false)?.active.session(&payload)?;
        (token.len() <= 16384).then_some(token)
    }

    /// Server-only. A trusted issuer override replaces just the issuer check.
    pub fn verify_jwt(&self, token: &str, issuer: Option<&str>) -> Option<Value> {
        if token.len() > 16384 {
            return None;
        }
        let h = decode_header(token).ok()?;
        if h.alg != Algorithm::EdDSA
            || h.typ.as_deref().is_some_and(|t| t != "JWT")
            || h.crit.is_some()
            || h.jwk.is_some()
            || h.jku.is_some()
        {
            return None;
        }
        let iss = issuer.unwrap_or(&self.options.issuer);
        if iss.trim().is_empty() {
            return None;
        }
        let mut v = Validation::new(Algorithm::EdDSA);
        v.leeway = 0;
        v.validate_nbf = true;
        v.set_required_spec_claims(&["iss", "aud", "exp", "sub"]);
        v.set_issuer(&[iss]);
        v.set_audience(&[&self.options.audience]);
        let key = self.current(false)?.lookup(h.kid.as_deref()?)?.clone();
        let c = decode::<Value>(token, &key, &v).ok()?.claims;
        if c["iss"] != iss
            || c["sub"].as_str()?.is_empty()
            || c.get("nbf")
                .is_some_and(|d| d.as_i64().is_none_or(|t| t > now()))
        {
            return None;
        }
        self.dates(&c)?;
        Some(c)
    }
}

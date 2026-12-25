//! Signed redirect queries in the Better Auth 1.7.32 format. The signature
//! never substitutes for a live session, explicit consent or PKCE.
use super::*;
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use ring::hmac;
use std::collections::BTreeMap;

impl Service {
    /// Accept the issuer's signed OAuth query for prelogin and continuation.
    /// Supply an independent issuer-specific secret, never the JWT seed.
    pub fn signed_queries(mut self, secret: &[u8]) -> io::Result<Self> {
        if secret.len() < 32 || self.query_key.is_some() {
            return Err(fail());
        }
        self.query_key = Some(Arc::new(hmac::Key::new(hmac::HMAC_SHA256, secret)));
        Ok(self)
    }
}

pub(super) fn validate(s: &Server, query: &str) -> Result<Request> {
    let pairs: Vec<(String, String)> = serde_urlencoded::from_str(query).map_err(|_| Denied)?;
    let mut fields = BTreeMap::new();
    let mut canonical = vec![];
    let mut names = Vec::new();
    for (name, value) in &pairs {
        if name != "sig" {
            canonical.push((name, value));
        }
        if name == "ba_param" {
            names.push(value.as_str());
            continue;
        }
        ensure(fields.insert(name.as_str(), value.as_str()).is_none())?;
    }
    let sig = fields.remove("sig").ok_or(Denied)?;
    // All supported field names and repeated ba_param values are ASCII.
    canonical.sort();
    let data = serde_urlencoded::to_string(canonical).map_err(|_| Denied)?;
    let sig = sig
        .trim_end_matches('=')
        .replace(['+', ' '], "-")
        .replace('/', "_");
    let bytes = URL_SAFE_NO_PAD.decode(sig).map_err(|_| Denied)?;
    hmac::verify(s.query_key.as_ref().ok_or(Denied)?, data.as_bytes(), &bytes)
        .map_err(|_| Denied)?;
    names.sort();
    let mut expected = fields.keys().copied().collect::<Vec<_>>();
    expected.push("ba_param");
    expected.sort();
    ensure(expected == names)?;
    let mut number = |k: &str| {
        fields
            .remove(k)
            .ok_or(Denied)?
            .parse::<i64>()
            .map_err(|_| Denied)
    };
    let issued = number("ba_iat")?;
    let expires = number("exp")?;
    let now = now_millis();
    ensure(
        (now - 600_000..=now).contains(&issued)
            && expires > now / 1000
            && expires <= issued / 1000 + 600,
    )?;
    let data = serde_urlencoded::to_string(fields).map_err(|_| Denied)?;
    let request: Request = serde_urlencoded::from_str(&data).map_err(|_| Denied)?;
    ensure(request.matches(s.client()?))?;
    Ok(request)
}

pub(in crate::provider) fn issue(s: &Server, request: &Request) -> Result<String> {
    let params = serde_urlencoded::to_string(request).map_err(|_| Denied)?;
    let mut pairs: Vec<(String, String)> =
        serde_urlencoded::from_str(&params).map_err(|_| Denied)?;
    let issued = now_millis();
    pairs.push(("ba_iat".into(), issued.to_string()));
    pairs.push(("exp".into(), (issued / 1000 + 600).to_string()));
    let names: Vec<_> = pairs.iter().map(|(name, _)| name.clone()).collect();
    pairs.extend(names.into_iter().map(|name| ("ba_param".into(), name)));
    pairs.push(("ba_param".into(), "ba_param".into()));
    pairs.sort();
    let data = serde_urlencoded::to_string(&pairs).map_err(|_| Denied)?;
    let sig = hmac::sign(s.query_key.as_ref().ok_or(Denied)?, data.as_bytes());
    pairs.push(("sig".into(), STANDARD.encode(sig)));
    serde_urlencoded::to_string(pairs).map_err(|_| Denied)
}

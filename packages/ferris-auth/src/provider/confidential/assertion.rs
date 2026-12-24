use super::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use ed25519_dalek::VerifyingKey;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use std::collections::HashMap;

pub(super) fn parse(v: &Value) -> Result<HashMap<String, DecodingKey>> {
    let keys = v["keys"].as_array().ok_or(Denied)?;
    ensure(v.as_object().ok_or(Denied)?.len() == 1 && (1..=5).contains(&keys.len()))?;
    let mut out = HashMap::new();
    for k in keys {
        let allowed = ["kid", "kty", "alg", "crv", "use", "x"];
        ensure(
            k.as_object()
                .ok_or(Denied)?
                .keys()
                .all(|n| allowed.contains(&n.as_str())),
        )?;
        ensure(
            k["kty"] == "OKP"
                && k["alg"] == "EdDSA"
                && k["crv"] == "Ed25519"
                && k.get("use").is_none_or(|u| u == "sig"),
        )?;
        let kid = claims::text(k, "kid")?;
        ensure(!kid.is_empty() && kid.len() <= 128)?;
        let bytes: [u8; 32] = B64
            .decode(claims::text(k, "x")?)
            .map_err(|_| Denied)?
            .try_into()
            .map_err(|_| Denied)?;
        ensure(
            !VerifyingKey::from_bytes(&bytes)
                .map_err(|_| Denied)?
                .is_weak(),
        )?;
        ensure(
            out.insert(kid.to_string(), DecodingKey::from_ed_der(&bytes))
                .is_none(),
        )?;
    }
    Ok(out)
}

pub(super) fn client(raw: &str) -> Result<String> {
    // Unverified selector only. The signature and both identifiers must
    // match the selected database record before accepting any assertion.
    let encoded = raw.split('.').nth(1).ok_or(Denied)?;
    let bytes = B64.decode(encoded).map_err(|_| Denied)?;
    let v: Value = serde_json::from_slice(&bytes).map_err(|_| Denied)?;
    Ok(claims::text(&v, "iss")?.into())
}

pub(super) async fn consume(
    tx: &Connection,
    raw: &str,
    key: &str,
    old: &str,
    url: &str,
) -> Result<()> {
    let keys = parse(&serde_json::from_str(old).map_err(|_| Denied)?)?;
    let h = jsonwebtoken::decode_header(raw).map_err(|_| Denied)?;
    let public = keys.get(&h.kid.ok_or(Denied)?).ok_or(Denied)?;
    let mut check = Validation::new(Algorithm::EdDSA);
    check.leeway = 0;
    check.validate_nbf = true;
    check.set_audience(&[url]);
    check.set_issuer(&[key]);
    let v = jsonwebtoken::decode::<Value>(raw, public, &check)
        .map_err(|_| Denied)?
        .claims;
    ensure(v["iss"] == key && v["sub"] == key && v["aud"] == url)?;
    let iat = v["iat"].as_i64().ok_or(Denied)?;
    let exp = v["exp"].as_i64().ok_or(Denied)?;
    let now = now_millis() / 1000;
    ensure(iat <= now && exp > now && iat >= exp.saturating_sub(300))?;
    let jti = claims::text(&v, "jti")?;
    ensure(!jti.is_empty())?;
    let replay = digest(&format!("private_key_jwt:{key}:{jti}"));
    let mut q = Query::insert();
    q.into_table("oauthClientAssertion")
        .columns(["id", "expiresAt"])
        .values_panic([replay[..32].into(), (exp * 1000).into()]);
    write(tx, &q).await
}

use super::*;
use auth_sea_orm::sea_query::Value as Bind;

pub(super) const FIELDS: [&str; 11] = [
    "name",
    "accessTokenTtl",
    "refreshTokenTtl",
    "signingAlgorithm",
    "signingKeyId",
    "allowedScopes",
    "customClaims",
    "dpopBoundAccessTokensRequired",
    "disabled",
    "metadata",
    "policyVersion",
];

/// Only the fixed issuer signing profile can be activated. Unsupported
/// enforcement options cannot be accepted as if they were operational.
pub(super) fn fields(body: &Value, prior: Option<&Value>, key: &str) -> Result<Vec<Bind>> {
    for k in body.as_object().ok_or(Denied)?.keys() {
        ensure(
            (k == "identifier" && prior.is_none())
                || (k != "policyVersion" && FIELDS.contains(&k.as_str())),
        )?;
    }
    let v = |k: &str| body.get(k).or_else(|| prior.and_then(|p| p.get(k)));
    let opt = |k: &str| v(k).filter(|x| !x.is_null());
    let ttl = |k: &str| {
        opt(k)
            .map(|x| x.as_i64().filter(|n| *n > 0).ok_or(Denied))
            .transpose()
    };
    let name = v("name")
        .map(|n| n.as_str().ok_or(Denied))
        .transpose()?
        .unwrap_or(key);
    let alg = opt("signingAlgorithm")
        .map(|x| x.as_str().ok_or(Denied))
        .transpose()?;
    ensure(matches!(alg, None | Some("EdDSA")))?;
    for k in ["signingKeyId", "customClaims"] {
        ensure(opt(k).is_none())?;
    }
    if let Some(x) = body.get("dpopBoundAccessTokensRequired") {
        ensure(x == false)?;
    }
    ensure(opt("dpopBoundAccessTokensRequired").is_none_or(|v| v == false))?;
    let meta = opt("metadata");
    ensure(meta.is_none_or(Value::is_object))?;
    let scopes = opt("allowedScopes");
    if let Some(x) = scopes {
        ensure(x.as_array().is_some_and(|a| a.iter().all(Value::is_string)))?;
    }
    let disabled = v("disabled")
        .map(|b| b.as_bool().ok_or(Denied))
        .transpose()?
        .unwrap_or(false);
    let version = opt("policyVersion")
        .map(|i| i.as_i64().ok_or(Denied))
        .transpose()?
        .unwrap_or(0)
        .checked_add(1)
        .ok_or(Denied)?;
    ensure(version > 0)?;
    Ok(vec![
        name.into(),
        ttl("accessTokenTtl")?.into(),
        ttl("refreshTokenTtl")?.into(),
        alg.map(str::to_owned).into(),
        Option::<String>::None.into(),
        scopes.map(Value::to_string).into(),
        Option::<String>::None.into(),
        false.into(),
        disabled.into(),
        meta.map(Value::to_string).into(),
        version.into(),
    ])
}

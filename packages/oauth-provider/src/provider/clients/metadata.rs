use super::*;
use auth_sea_orm::sea_query::Value as Bind;

pub(super) const COLS: [&str; 6] = ["name", "uri", "icon", "tos", "policy", "contacts"];
pub(super) const NAMES: [&str; 6] = [
    "client_name",
    "client_uri",
    "logo_uri",
    "tos_uri",
    "policy_uri",
    "contacts",
];
pub(super) const FIELDS: [&str; 4] = ["redirectUris", "scopes", "disabled", "updatedAt"];

fn urls(v: &Value) -> Result<()> {
    let a = v.as_array().ok_or(Denied)?;
    ensure(!a.is_empty() && a.iter().all(|u| u.as_str().and_then(secure).is_some()))
}

pub(super) fn validate(
    cl: &Client,
    old: Option<&Value>,
    input: &Value,
    admin: bool,
) -> Result<Vec<Bind>> {
    for (k, v) in input.as_object().ok_or(Denied)? {
        match k.as_str() {
            "redirect_uris" => urls(v)?,
            "client_name" => ensure(v.is_string())?,
            "client_uri" | "logo_uri" | "tos_uri" | "policy_uri" => {
                ensure(v.as_str().and_then(secure).is_some())?
            }
            "contacts" => ensure(v.as_array().is_some_and(|a| {
                !a.is_empty() && a.iter().all(|s| s.as_str().is_some_and(|s| !s.is_empty()))
            }))?,
            "scope" => ensure(v == cl.scope.as_str())?,
            "token_endpoint_auth_method" if old.is_none() => ensure(v == "none")?,
            "grant_types" => ensure(v == &json!(["authorization_code"]))?,
            "response_types" => ensure(v == &json!(["code"]))?,
            "disabled" if admin => ensure(v.is_boolean())?,
            _ => return Err(Denied),
        }
    }
    let val = |k: &str| input.get(k).or_else(|| old.and_then(|prev| prev.get(k)));
    let uris = val("redirect_uris").ok_or(Denied)?;
    urls(uris)?;
    if let Some(prior) = old {
        ensure(prior["scope"] == cl.scope)?;
    }
    let disabled = val("disabled").and_then(Value::as_bool).unwrap_or(false);
    let mut values: Vec<Bind> = vec![
        uris.to_string().into(),
        provision::list(&cl.scope).into(),
        disabled.into(),
        now_millis().into(),
    ];
    for k in NAMES {
        let text = val(k)
            .map(|v| {
                if k == "contacts" {
                    Ok(v.to_string())
                } else {
                    v.as_str().map(str::to_owned).ok_or(Denied)
                }
            })
            .transpose()?;
        values.push(text.into());
    }
    Ok(values)
}

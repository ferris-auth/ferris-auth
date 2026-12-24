use super::*;
use auth_core::storage::passkeys::Details;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Proof {
    response: Value,
    name: Option<String>,
    #[serde(default)]
    create_session: bool,
    code: Option<String>,
}

fn failed() -> Response {
    error(
        Code::BAD_REQUEST,
        "FAILED_TO_VERIFY_REGISTRATION",
        "Failed to verify registration",
    )
}

pub(super) async fn verify<H: Host>(
    State(host): State<Arc<H>>,
    h: HeaderMap,
    Json(input): Json<Proof>,
) -> AuthResult<Response> {
    let db = host.connect()?;
    let owner = host.enrollment(&db, &h).await?;
    let state = match take(host.as_ref(), &db, &h, "registration").await {
        Ok(state) => state,
        Err(e) => return Ok(e),
    };
    if state["user"] != owner.id || state["session"] != owner.session {
        return Ok(error(
            Code::UNAUTHORIZED,
            "YOU_ARE_NOT_ALLOWED_TO_REGISTER_THIS_PASSKEY",
            "You are not allowed to register this passkey",
        ));
    }
    let Ok(reg) = serde_json::from_value::<RegisterPublicKeyCredential>(input.response) else {
        return Ok(failed());
    };
    let challenge = serde_json::from_value(state["challenge"].clone()).map_err(unavailable)?;
    let Ok(key) = host.web()?.finish_passkey_registration(&reg, &challenge) else {
        return Ok(failed());
    };
    let offered = state["params"].as_array().ok_or_else(bad)?;
    if reg.type_ != "public-key"
        || reg.id != store::encoded(&key)
        || &reg.raw_id != key.cred_id()
        || !offered
            .iter()
            .any(|p| p["alg"] == *key.cred_algorithm() as i32)
    {
        return Ok(failed());
    }
    let fallback = if let Some(hook) = host.options().after_registration {
        hook(Registered {
            owner: &owner,
            credential: &key,
            response: &reg,
            context: state["context"].as_str(),
        })?
    } else {
        None
    };
    let name = [input.name.as_deref(), fallback.as_deref()]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|n| !n.is_empty());
    if name.is_some_and(|n| n.len() > 256) {
        return Err(bad());
    }
    let transports = json!(reg.response.transports);
    let transports = transports
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(",");
    let details = Details {
        name,
        transports: Some(&transports),
        aaguid: Some(&encoding::aaguid(&reg)?),
    };
    let public = encoding::public(&key)?;
    let verified = if input.create_session {
        Some(host.factor(&db, &owner.id, input.code).await?)
    } else {
        None
    };
    let tx = host.begin(&db, true).await?;
    let result = async {
        let id = store::add(host.as_ref(), &tx, &owner, &key, Some(details)).await?;
        let keys = metadata::read(host.as_ref(), &tx, &owner.id).await?;
        let mut item = keys.into_iter().find(|k| k["id"] == id).ok_or_else(bad)?;
        item["publicKey"] = json!(public);
        if let Some(record) = verified {
            host.issue_on(&tx, &h, record, Some(item)).await
        } else {
            Ok(Json(item).into_response())
        }
    }
    .await;
    host.end(tx, result.as_ref().is_ok_and(|r| r.status().is_success()))
        .await?;
    result
}

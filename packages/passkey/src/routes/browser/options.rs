use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Input {
    name: Option<String>,
    context: Option<String>,
    authenticator_attachment: Option<AuthenticatorAttachment>,
}

pub(super) async fn register<H: Host>(
    State(host): State<Arc<H>>,
    h: HeaderMap,
    Query(q): Query<Input>,
) -> AuthResult<Response> {
    let db = host.connect()?;
    let owner = host.enrollment(&db, &h).await?;
    let keys = store::load(host.as_ref(), &db, &owner.id).await?;
    if keys.len() >= 10 {
        return Err(bad());
    }
    let ids = keys.iter().map(|k| k.cred_id().clone()).collect();
    let name = q
        .name
        .as_deref()
        .filter(|n| !n.is_empty())
        .unwrap_or(&owner.username);
    let (request, challenge) = host
        .web()?
        .start_passkey_registration(
            owner.id.parse().map_err(unavailable)?,
            name,
            &owner.name,
            Some(ids),
        )
        .map_err(|_| bad())?;
    let mut out = json!(request.public_key);
    out["excludeCredentials"] = descriptors(host.as_ref(), &db, &owner.id).await?;
    let config = host.options();
    if let Some(name) = config.rp_name {
        out["rp"]["name"] = json!(name);
    }
    let selection = &mut out["authenticatorSelection"];
    selection["residentKey"] = json!(if config.require_resident_key {
        "required"
    } else {
        "preferred"
    });
    selection["requireResidentKey"] = json!(config.require_resident_key);
    if let Some(attachment) = q.authenticator_attachment.or(config.attachment) {
        selection["authenticatorAttachment"] = json!(attachment);
    }
    if !config.algorithms.is_empty() {
        let algs = out["pubKeyCredParams"].as_array_mut().ok_or_else(bad)?;
        algs.retain(|p| config.algorithms.iter().any(|a| p["alg"] == *a as i32));
        if algs.is_empty() {
            return Err(bad());
        }
    }
    extensions(&mut out, config.registration_extensions, &h)?;
    let state = json!({"type":"registration","challenge":challenge,"user":owner.id,
        "session":owner.session,"context":q.context,"params":out["pubKeyCredParams"]});
    send(host.as_ref(), &db, out, state).await
}

pub(super) async fn login<H: Host>(
    State(host): State<Arc<H>>,
    h: HeaderMap,
) -> AuthResult<Response> {
    let _permit = host.admit_discovery(&h).await?;
    let db = host.connect()?;
    let (options, challenge) = host
        .web()?
        .start_discoverable_authentication()
        .map_err(unavailable)?;
    let mut out = json!(options.public_key);
    out.as_object_mut()
        .ok_or_else(bad)?
        .remove("allowCredentials");
    let mut state = json!({"type":"authentication","challenge":challenge});
    match host.current(&db, &h).await {
        Ok(owner) => {
            let list = descriptors(host.as_ref(), &db, &owner.id).await?;
            if let Some(items) = list.as_array().filter(|items| !items.is_empty()) {
                state["user"] = json!(owner.id);
                state["allow"] = json!(items.iter().map(|item| &item["id"]).collect::<Vec<_>>());
                out["allowCredentials"] = list;
            }
        }
        Err((Code::UNAUTHORIZED, _)) => (),
        Err(err) => return Err(err),
    }
    extensions(&mut out, host.options().authentication_extensions, &h)?;
    send(host.as_ref(), &db, out, state).await
}

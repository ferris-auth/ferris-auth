use super::*;

#[derive(Deserialize)]
pub(super) struct Proof {
    response: Value,
    code: Option<String>,
}

fn failed() -> Response {
    error(
        Code::BAD_REQUEST,
        "AUTHENTICATION_FAILED",
        "Authentication failed",
    )
}

fn missing() -> Response {
    error(Code::UNAUTHORIZED, "PASSKEY_NOT_FOUND", "Passkey not found")
}

pub(super) async fn verify<H: Host>(
    State(host): State<Arc<H>>,
    h: HeaderMap,
    Json(input): Json<Proof>,
) -> AuthResult<Response> {
    let db = host.connect()?;
    let state = match take(host.as_ref(), &db, &h, "authentication").await {
        Ok(state) => state,
        Err(e) => return Ok(e),
    };
    let Ok(assertion) = serde_json::from_value::<PublicKeyCredential>(input.response) else {
        return Ok(failed());
    };
    if assertion.type_ != "public-key" || assertion.id != URL_SAFE_NO_PAD.encode(&assertion.raw_id)
    {
        return Ok(failed());
    }
    let web = host.web()?;
    let user = if let Some(user) = state["user"].as_str() {
        let id = Uuid::parse_str(user).map_err(unavailable)?;
        if assertion
            .get_user_unique_id()
            .is_some_and(|u| u != id.as_bytes())
            || !state["allow"]
                .as_array()
                .is_some_and(|a| a.iter().any(|v| *v == assertion.id))
        {
            return Ok(missing());
        }
        user.to_owned()
    } else {
        let Ok((id, _)) = web.identify_discoverable_authentication(&assertion) else {
            return Ok(missing());
        };
        id.to_string()
    };
    let Some(key) = store::load(host.as_ref(), &db, &user)
        .await?
        .into_iter()
        .find(|k| k.cred_id() == &assertion.raw_id)
    else {
        return Ok(missing());
    };
    let challenge = serde_json::from_value(state["challenge"].clone()).map_err(unavailable)?;
    let Ok(result) = web.finish_discoverable_authentication_v2(&assertion, challenge, &key) else {
        return Ok(failed());
    };
    if !result.user_verified() || result.cred_id() != key.cred_id() {
        return Ok(failed());
    }
    if let Some(hook) = host.options().after_authentication {
        hook(Authenticated {
            user_id: &user,
            result: &result,
            response: &assertion,
        })?;
    }
    let record = host.factor(&db, &user, input.code).await?;
    let tx = host.begin(&db, true).await?;
    let issued = async {
        finish::advance(host.as_ref(), &tx, &user, key, result).await?;
        host.issue_on(&tx, &h, record, None).await
    }
    .await;
    host.end(tx, issued.as_ref().is_ok_and(|r| r.status().is_success()))
        .await?;
    issued
}

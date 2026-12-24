use super::*;

pub(super) async fn scoped_organizations(
    auth: &Auth,
    db: &crate::storage::Connection,
    user: &str,
    org: &str,
) -> Result<Value, ApiError> {
    let organizations = crate::plugins::organization::user_organizations(auth.adapter, db, user)
        .await
        .map_err(|error| ApiError {
            status: error.status,
            code: error.code,
        })?;
    let organization = organizations
        .as_array()
        .and_then(|items| items.iter().find(|item| item["id"].as_str() == Some(org)))
        .ok_or_else(invalid_reference)?;
    Ok(json!([organization]))
}

pub(super) fn invalid_reference() -> ApiError {
    ApiError {
        status: 401,
        code: "INVALID_REFERENCE_ID_FROM_API_KEY",
    }
}

pub(super) fn failure(error: ApiError) -> Response {
    if error.status >= 500 {
        return unavailable("API key lookup failed").into_response();
    }
    let (code, message) = match error.code {
        "KEY_DISABLED" => (error.code, "API Key is disabled"),
        "KEY_EXPIRED" => (error.code, "API Key has expired"),
        "KEY_NOT_FOUND" => (error.code, "API Key not found"),
        "USAGE_EXCEEDED" => (error.code, "API Key has reached its usage limit"),
        "RATE_LIMIT_EXCEEDED" => ("RATE_LIMITED", "Rate limit exceeded."),
        "INVALID_REFERENCE_ID_FROM_API_KEY" => (error.code, "Invalid reference ID from API key"),
        _ => ("INVALID_API_KEY", "Invalid API key."),
    };
    super::super::errors::error(
        StatusCode::from_u16(error.status).unwrap_or(StatusCode::UNAUTHORIZED),
        code,
        message,
    )
}

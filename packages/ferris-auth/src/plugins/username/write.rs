use super::*;
use auth_core::username::{UsernameDisplayOptions, UsernameValidationOrder, UsernameWriteOptions};

pub(super) fn username(
    name: &str,
    options: Option<UsernameWriteOptions>,
) -> Result<String, Response> {
    let validate = |name: &str| {
        input::validate(name).map_err(|mut error| {
            *error.status_mut() = StatusCode::BAD_REQUEST;
            if name.is_empty() {
                return crate::auth::errors::error(
                    StatusCode::BAD_REQUEST,
                    "USERNAME_TOO_SHORT",
                    "Username is too short",
                );
            }
            error
        })
    };
    let Some(options) = options else {
        return validate(name);
    };
    if options.validation_order == UsernameValidationOrder::BeforeNormalization {
        validate(name)?;
    }
    validate(&(options.normalize)(name))
}

/// Apply the configured display validator at its selected stage and bound the result.
pub(super) fn display(
    value: &str,
    options: Option<UsernameDisplayOptions>,
) -> Result<String, Response> {
    let safe = |v: &str| v.len() <= 256 && !v.chars().any(char::is_control);
    if !safe(value) {
        return Err(invalid());
    }
    let Some(options) = options else {
        return Ok(value.to_owned());
    };
    let normalized = (options.normalize)(value);
    if !safe(&normalized) {
        return Err(invalid());
    }
    let candidate = match options.validation_order {
        UsernameValidationOrder::BeforeNormalization => value,
        UsernameValidationOrder::AfterNormalization => &normalized,
    };
    if !(options.validate)(candidate) {
        return Err(crate::auth::errors::error(
            StatusCode::BAD_REQUEST,
            "INVALID_DISPLAY_USERNAME",
            "Display username is invalid",
        ));
    }
    Ok(normalized)
}

pub(super) fn invalid() -> Response {
    crate::auth::errors::error(
        StatusCode::BAD_REQUEST,
        "VALIDATION_ERROR",
        "Invalid request",
    )
}

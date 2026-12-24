use super::*;
use auth_core::username::UsernameValidationOrder;

pub(super) fn validate(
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

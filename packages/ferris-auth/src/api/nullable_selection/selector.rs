use super::*;

pub(super) fn choose<'a>(
    input: &Value,
    orgs: &'a Value,
    current: Option<&str>,
) -> Result<&'a Value, ApiError> {
    static EMPTY: Value = Value::Null;
    if input.get("organizationId") == Some(&Value::Null) {
        return Ok(&EMPTY);
    }
    let parse = |key: &str| {
        input
            .get(key)
            .map(|v| {
                v.as_str().ok_or(ApiError {
                    status: 400,
                    code: "VALIDATION_ERROR",
                })
            })
            .transpose()
            .map(|v| v.filter(|s| !s.is_empty()))
    };
    let id = parse("organizationId")?;
    let slug = parse("organizationSlug")?;
    let selector = match (id, slug, current) {
        (Some(id), _, _) => ("id", id),
        (None, Some(slug), _) => ("slug", slug),
        (None, None, Some(id)) => ("id", id),
        (None, None, None) => return Ok(&EMPTY),
    };
    orgs.as_array()
        .and_then(|items| items.iter().find(|org| org[selector.0] == selector.1))
        .ok_or(ApiError {
            status: 403,
            code: "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION",
        })
}

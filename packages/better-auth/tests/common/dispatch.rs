use super::{Connection, Value};
use better_auth::adapters::Adapter;

pub(super) fn selected() -> Adapter {
    #[cfg(feature = "sea-orm")]
    return better_auth::adapters::SeaOrmAdapter.into();
    #[cfg(not(feature = "sea-orm"))]
    return Adapter::default();
}
pub async fn verify_key(
    db: &Connection,
    raw: &str,
    config: &str,
    org: &str,
    resource: &str,
    action: &str,
) -> Result<Value, auth_api_key::ApiError> {
    auth_api_key::verify_key_with(
        selected().key_compiler(),
        db,
        raw,
        config,
        org,
        resource,
        action,
    )
    .await
}

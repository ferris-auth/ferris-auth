use super::*;
use crate::plugins::organization::PreparedDeletion;
use crate::storage::Transaction;
use axum::http::HeaderMap;

pub(super) async fn respond(
    auth: &Auth,
    tx: Transaction,
    current: Current,
    headers: &HeaderMap,
    input: &Value,
) -> AuthResult<Response> {
    let organization =
        Organization::configured(auth.plugins.organization_options().unwrap_or_default());
    let prepared = match organization
        .prepare_deletion(auth.adapter, &tx, &current.id, input)
        .await
    {
        Ok(plan) => plan,
        Err(error) => {
            tx.rollback().await.map_err(unavailable)?;
            return Ok(api_error(error));
        }
    };
    match remove(auth, &tx, &current, headers, prepared).await {
        Ok(Ok(value)) => {
            tx.commit().await.map_err(unavailable)?;
            Ok(Json(value).into_response())
        }
        Ok(Err(error)) => {
            tx.rollback().await.map_err(unavailable)?;
            Ok(api_error(error))
        }
        Err(error) => {
            tx.rollback().await.map_err(unavailable)?;
            Err(error)
        }
    }
}

async fn remove(
    auth: &Auth,
    db: &Connection,
    current: &Current,
    headers: &HeaderMap,
    prepared: PreparedDeletion,
) -> AuthResult<Result<Value, ApiError>> {
    let organization = prepared.organization();
    let memberships = user_organizations(auth.adapter, db, &current.user)
        .await
        .map_err(|error| unavailable(error.code))?;
    let has_surviving_seat = memberships
        .as_array()
        .is_some_and(|orgs| orgs.iter().any(|org| org["id"] != organization));
    // The existing delete triggers revoke all sessions still selecting the tenant.
    // Clear just this authorized actor's session while a current seat makes it usable.
    let preserve = current.organization.as_deref() == Some(organization) && has_surviving_seat;
    if preserve {
        current.change(auth, db, headers, None).await?;
    }
    let deleted = prepared.execute(auth.adapter, db).await;
    if deleted.is_ok() && preserve {
        let retained = Current::read(auth, db, headers).await?.filter(|found| {
            found.id == current.id
                && found.user == current.user
                && found.expires == current.expires
                && found.organization.is_none()
        });
        if retained.is_none() {
            return Err(identity::denied());
        }
    }
    Ok(deleted)
}

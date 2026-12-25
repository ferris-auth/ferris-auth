use super::*;
use axum::{body::Bytes, extract::Query as Params};

mod consent;
mod continuation;
mod signed;
pub(super) use continuation::routes as continuation;
pub(super) use signed::issue as sign_query;
mod public;

pub(super) fn routes(r: Router<Arc<Server>>) -> Router<Arc<Server>> {
    r.route("/api/auth/oauth2/authorize", post(submit))
        .route("/api/auth/oauth2/public-client", get(public::lookup))
        .route("/api/auth/oauth2/get-consents", get(consent::list))
        .route("/api/auth/oauth2/get-consent", get(consent::get_one))
        .route("/api/auth/oauth2/update-consent", post(consent::update))
        .route("/api/auth/oauth2/delete-consent", post(consent::delete))
}

// Upstream takes the authorization request from the form alone on POST.
// Use the identical PKCE checks and session-bound approval as GET.
async fn submit(state: State<Arc<Server>>, h: HeaderMap, body: Bytes) -> Result<Response> {
    let request = form(&h, &body)?;
    authorize::start(state, h, Params(request)).await
}

fn absent(reason: &str) -> Response {
    (
        StatusCode::NOT_FOUND,
        Json(json!({"error":"not_found","error_description":reason})),
    )
        .into_response()
}

async fn owner(
    s: &Server,
    h: &HeaderMap,
    action: impl AsyncFnOnce(&Connection, &Account, &Client) -> Result<Response>,
) -> Result<Response> {
    let db = s.connection()?;
    db::run(&db, async |tx| {
        let Ok(a) = s.browser_account(tx, h).await else {
            return Ok((
                StatusCode::UNAUTHORIZED,
                Json(json!({"message":"Unauthorized","code":"UNAUTHORIZED"})),
            )
                .into_response());
        };
        if s.approved(&a).is_err() {
            return Ok(StatusCode::FORBIDDEN.into_response());
        }
        if s.binding(tx).await.is_err() {
            return Ok(absent("client not found"));
        }
        action(tx, &a, s.client()?).await
    })
    .await
}

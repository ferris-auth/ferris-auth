use super::*;
use axum::{extract::Query as Params, http::header::LOCATION, response::Html};
use tickets::Grant;

pub(super) async fn get_start(
    state: State<Arc<Server>>,
    h: HeaderMap,
    params: Params<Request>,
) -> Result<Response> {
    let s = &state.0;
    let Some(login) = &s.authorization_login_page else {
        return start(state, h, params).await;
    };
    let request = params.0;
    ensure(request.matches(s.client()?) && (request.nonce.is_none() || s.oidc))?;
    let c = s.connection()?;
    let page = db::run(&c, async |tx| {
        s.binding(tx).await?;
        if let Ok(account) = s.browser_account(tx, &h).await {
            s.approved(&account)?;
            s.continuation_page.as_deref().ok_or(Denied)
        } else {
            Ok(login.as_str())
        }
    })
    .await?;
    let query = self_service::sign_query(s, &request)?;
    let location = format!("{page}?{query}");
    Ok((StatusCode::FOUND, [(LOCATION, location)]).into_response())
}

pub async fn start(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Params(request): Params<Request>,
) -> Result<Response> {
    let cl = s.client()?;
    ensure(request.matches(cl) && (request.nonce.is_none() || s.oidc))?;
    let c = s.connection()?;
    let grant = db::run(&c, async |tx| {
        let bind = s.binding(tx).await?;
        let Ok(a) = s.browser_account(tx, &h).await else {
            return Ok(None);
        };
        s.approved(&a)?;
        let pending = Grant {
            id: id(),
            request,
            session: a.session.clone(),
            binding: tickets::binding(&a, &bind),
        };
        let ticket = pending.store(tx, "approval", 300).await?;
        Ok(Some((a, ticket)))
    })
    .await?;
    let Some((a, ticket)) = grant else {
        // SameSite=Strict may omit the session on the initial navigation.
        // Only the user can resume. No query is forwarded to the login page.
        return Ok(Html(format!(
            r#"<!doctype html><meta name=viewport content="width=device-width">
<title>Sign in</title><h1>Sign in required</h1>
<a rel="noopener noreferrer" target="_blank" href="{}/">Open sign-in</a>
<p>Return here after signing in.</p><a href="">Continue</a>"#,
            s.browser
        ))
        .into_response());
    };
    let org = Uuid::parse_str(&a.organization).map_err(|_| Denied)?;
    // The client ID and scope are restricted to simple atoms. The resource
    // must be an already canonical HTTPS URL and is escaped for HTML.
    let resource = cl
        .resource
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let html = format!(
        r#"<!doctype html><meta name=viewport content="width=device-width">
<title>Authorize access</title><h1>Authorize {}</h1>
<p>Resource: {resource}</p><p>Organization: {org}</p>
<p>Permission: {} for five minutes</p>
<form method="post" action="/api/auth/oauth2/consent">
<input type="hidden" name="approval" value="{ticket}">
<button name="accept" value="false">Deny</button>
<button name="accept" value="true">Allow</button></form>"#,
        cl.id, cl.scope
    );
    let mut page = Html(html).into_response();
    let callback = secure(&cl.redirect)
        .ok_or(Denied)?
        .origin()
        .ascii_serialization();
    let policy = format!(
        "default-src 'none'; form-action 'self' {callback}; frame-ancestors 'none'; base-uri 'none'"
    );
    page.headers_mut().insert(
        "content-security-policy",
        policy.parse().map_err(|_| Denied)?,
    );
    Ok(page)
}

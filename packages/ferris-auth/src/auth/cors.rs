use std::{sync::Arc, time::Duration};

use axum::{
    extract::{Request, State},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tokio::time::timeout;

use super::{Auth, unavailable};
mod last_login;
mod session_read;

pub(super) async fn browser_origin(
    State(auth): State<Arc<Auth>>,
    mut request: Request,
    next: Next,
) -> Response {
    let explicit = matches_origin(request.headers(), &auth.origin);
    if !(explicit || (auth.managed.is_none() && session_read::allows(&auth.origin, &request))) {
        return StatusCode::FORBIDDEN.into_response();
    }
    protect_request(request.headers_mut());
    let path = request.uri().path().to_owned();
    let login = request.uri().path() == "/sign-in/username";
    let mut response = if request.method() == Method::OPTIONS {
        StatusCode::NO_CONTENT.into_response()
    } else {
        let run = async {
            if let Some(response) = super::key_session::intercept(
                &auth,
                request.extensions(),
                request.method(),
                &path,
                request.headers(),
            )
            .await
            {
                return response;
            }
            next.run(request).await
        };
        match timeout(Duration::from_secs(15), run).await {
            Ok(response) => response,
            Err(error) => unavailable(error).into_response(),
        }
    };
    response = super::errors::normalize(response, login);
    if auth.plugins.has("last-login-method") {
        let options = auth.plugins.last_login_options();
        if let Some(options) = options.filter(|o| o.store_in_database && auth.managed.is_none()) {
            // This optional hint must never fail a committed sign-in.
            let write = last_login::remember(&auth, &path, &response, options);
            let _ = timeout(Duration::from_secs(2), write).await;
        }
        crate::plugins::last_login_method::after(&path, &mut response, options).await;
    }
    let headers = response.headers_mut();
    for (name, value) in headers.iter_mut() {
        if name == header::SET_COOKIE {
            value.set_sensitive(true);
        }
    }
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    headers.append(header::VARY, HeaderValue::from_static("Origin"));
    headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, auth.origin.clone());
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
        HeaderValue::from_static("true"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("Content-Type"),
    );
    response
}

fn matches_origin(headers: &axum::http::HeaderMap, expected: &HeaderValue) -> bool {
    let mut values = headers.get_all(header::ORIGIN).iter();
    values.next() == Some(expected) && values.next().is_none()
}

fn protect_request(headers: &mut axum::http::HeaderMap) {
    for (name, value) in headers.iter_mut() {
        if matches!(name.as_str(), "cookie" | "authorization" | "x-api-key") {
            value.set_sensitive(true);
        }
    }
}

#[cfg(test)]
mod tests;

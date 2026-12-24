use super::super::{Auth, cookie, now_millis};
use crate::adapters::Operation;
use crate::plugins::last_login_method::{LastLoginOptions, issued_cookie, method};
use auth_core::storage::system::Op;
use axum::response::Response;

pub(super) fn remember<'a>(
    auth: &'a Auth,
    path: &str,
    response: &Response,
    options: &LastLoginOptions,
) -> impl std::future::Future<Output = ()> + Send + 'a + use<'a> {
    // Resolve the response before awaiting. Do not retain or log a raw bearer.
    let values = method(path, options, response)
        .zip(issued_cookie(response))
        .and_then(|(method, token)| {
            (token.len() == 43
                && token
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)))
            .then(|| (method.to_owned(), cookie::digest(token)))
        });
    async move {
        let Some((method, digest)) = values else {
            return;
        };
        if let Ok(db) = auth.database.connect() {
            let op = Op::LastLogin {
                method: &method,
                digest: &digest,
                now: now_millis(),
            };
            // The adapter updates only a still-eligible session's user.
            let _ = auth.adapter.execute(&db, Operation::System(op)).await;
        }
    }
}

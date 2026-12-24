use axum::http::Uri;
use std::io;
pub(super) fn validate(origin: &str) -> io::Result<()> {
    let uri: Uri = origin.parse().map_err(io::Error::other)?;
    let valid_origin = uri.scheme_str() == Some("https")
        && uri
            .authority()
            .is_some_and(|authority| !authority.as_str().contains('@'))
        && uri.path() == "/"
        && uri.query().is_none()
        && !origin.ends_with('/');
    if !valid_origin {
        return Err(io::Error::other(
            "origin must be an HTTPS origin without a trailing slash",
        ));
    }
    Ok(())
}

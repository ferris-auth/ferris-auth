use super::*;
use axum::http::HeaderMap;

#[test]
fn explicit_origin_is_a_single_value() {
    let expected = HeaderValue::from_static("https://example.org");
    let mut h = HeaderMap::new();
    assert!(!matches_origin(&h, &expected));
    h.append(header::ORIGIN, expected.clone());
    assert!(matches_origin(&h, &expected));
    for extra in [
        expected.clone(),
        HeaderValue::from_static("https://other.example"),
    ] {
        let mut repeated = h.clone();
        repeated.append(header::ORIGIN, extra);
        assert!(!matches_origin(&repeated, &expected));
    }
}

#[test]
fn credential_fields_are_redacted_without_rewriting_values() {
    let mut h = HeaderMap::new();
    for key in ["authorization", "cookie", "x-api-key"] {
        h.append(key, HeaderValue::from_static("first-private"));
        h.append(key, HeaderValue::from_static("second-private"));
    }
    h.insert(header::ACCEPT, HeaderValue::from_static("application/json"));
    let original = h.clone();
    protect_request(&mut h);
    assert_eq!(h, original);
    assert!(!format!("{h:?}").contains("private"));
    assert!(!h[header::ACCEPT].is_sensitive());
}

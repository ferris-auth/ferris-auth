use super::*;

const TOKEN: &str = "abcdefghijklmnopqrstuvwxyz0123456789ABCDE-_";

#[test]
fn one_session_survives_split_fields_and_unrelated_cookies() {
    let mut h = HeaderMap::new();
    for raw in [
        "pref=a=b",
        &format!("{COOKIE}={TOKEN}; theme=light"),
        "pref=c",
    ] {
        h.append(header::COOKIE, raw.parse().unwrap());
    }
    assert_eq!(session_token(&h), Some(TOKEN));
    assert_eq!(session_digest(&h), Some(digest(TOKEN)));
}

#[test]
fn ambiguous_sessions_never_select_a_credential() {
    let good = format!("{COOKIE}={TOKEN}");
    for other in [
        &good,
        &format!("{COOKIE}="),
        &format!("{COOKIE} =bad"),
        &format!("{COOKIE}=bad"),
    ] {
        for (first, second) in [(&good, other), (other, &good)] {
            let mut h = HeaderMap::new();
            h.append(header::COOKIE, first.parse().unwrap());
            h.append(header::COOKIE, second.parse().unwrap());
            assert!(session_digest(&h).is_none());
            h.insert(
                header::COOKIE,
                format!("{first}; {second}").parse().unwrap(),
            );
            assert!(session_digest(&h).is_none());
        }
    }
}

#[test]
fn issued_cookie_redacts_debug_but_preserves_wire_format() {
    let response = with_session_cookie((), TOKEN, 60);
    let cookie = &response.headers()[header::SET_COOKIE];
    assert!(cookie.is_sensitive());
    assert!(!format!("{:?}", response.headers()).contains(TOKEN));
    assert_eq!(
        cookie,
        &format!("{COOKIE}={TOKEN}; Path=/; Max-Age=60; Secure; HttpOnly; SameSite=Strict")
    );
}

#[test]
fn unreadable_cookie_field_does_not_fall_through_to_another_session() {
    let mut h = HeaderMap::new();
    h.append(
        header::COOKIE,
        HeaderValue::from_bytes(b"opaque=\xff").unwrap(),
    );
    h.append(header::COOKIE, format!("{COOKIE}={TOKEN}").parse().unwrap());
    assert!(session_token(&h).is_none());
}

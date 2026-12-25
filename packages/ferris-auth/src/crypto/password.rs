use std::io;

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};

pub(super) fn normalize_username(value: &str) -> Option<String> {
    let name = value.trim();
    ((3..=32).contains(&name.len())
        && name.as_bytes()[0].is_ascii_alphanumeric()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)))
    .then(|| name.to_ascii_lowercase())
}

pub(crate) fn normalize_email(value: &str) -> Option<String> {
    let email = value.trim();
    let (local, domain) = email.split_once('@')?;
    let trimmed_domain = !domain.starts_with('.') && !domain.ends_with('.');
    (!local.is_empty()
        && !domain.is_empty()
        && trimmed_domain
        && !domain.contains('@')
        && email.len() <= 254
        && email.bytes().all(|byte| byte.is_ascii_graphic()))
    .then(|| email.to_ascii_lowercase())
}

pub(super) fn valid_password(password: &str) -> bool {
    (15..=128).contains(&password.chars().count())
}

pub(super) fn hash_password(password: &str) -> io::Result<String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|_| io::Error::other("Password hashing failed"))
}

pub(super) fn verify_password(password: &str, hash: Option<&str>) -> bool {
    match hash {
        Some(hash) => PasswordHash::new(hash).is_ok_and(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        }),
        None => {
            let _ = hash_password(password);
            false
        }
    }
}

#[test]
fn stored_argon2id_v19_remains_valid() {
    // Synthetic PHC fixture from argon2 0.5.3.
    let old = "$argon2id$v=19$m=19456,t=2,p=1$CQkJCQkJCQkJCQkJCQkJCQ$kyBuTQUhMkjMyoCkQstTJbFS5oMeC2+MLNlw8IDF6d8";
    assert!(verify_password("synthetic fixture", Some(old)));
    assert!(!verify_password("other", Some(old)));
    let new = hash_password("synthetic fixture").unwrap();
    assert!(new.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
    assert!(verify_password("synthetic fixture", Some(&new)));
}

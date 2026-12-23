use better_auth::{Builder, plugins::*};

#[test]
fn resolve_primary_methods_without_mounting_phone_routes() {
    for method in ["username", "phone-number"] {
        assert_eq!(resolve_method(&format!("/sign-in/{method}")), Some(method));
    }
    assert_eq!(
        resolve_method("/passkey/verify-authentication"),
        Some("passkey")
    );
    for path in [
        "/sign-in/phone",
        "/phone-number/verify",
        "/sign-out",
        "/two-factor/confirm",
    ] {
        assert_eq!(resolve_method(path), None);
    }
    assert!(Builder::default().plugin(phone_number()).is_err());
}

#[test]
fn issuer_is_an_option_on_a_single_factor_plugin() {
    for invalid in ["", "  ", "embedded:colon", "bad\nlabel"] {
        assert!(
            Builder::default()
                .plugin(two_factor_with_issuer(invalid))
                .is_err()
        );
    }
    let ordinary = Builder::default().plugin(two_factor()).unwrap();
    assert!(ordinary.plugins().totp_issuer().is_none());
    assert!(ordinary.plugin(two_factor_with_issuer("Fixture")).is_err());
}

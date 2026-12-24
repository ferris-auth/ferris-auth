use super::*;
pub const STRICT: &str = "core username admin organization";
pub const PROFILES: &[&str] = &[
    "core",
    "core organization",
    "core organization teams",
    STRICT,
    "core username admin organization two-factor",
    "core username admin organization passkey",
    "core username admin organization api-key",
    "core username admin organization teams",
    FULL,
];
pub fn state(p: &str) -> String {
    let mut extra = String::from("auth_schema.version");
    if p.contains("admin") {
        extra.push_str(" auth_install.version auth_install.organizationId")
    }
    if p.contains("two-factor") {
        extra.push_str(" factor_session.sessionId factor_session.userId factor_state.userId factor_state.lastStep factor_state.pendingSession factor_state.pendingUntil")
    }
    if p.contains("api-key") {
        extra.push_str(
            " key_scope.keyId key_scope.organizationId key_scope.issuerId key_scope.windowStart",
        )
    }
    extra
}
pub fn profile(p: &str) -> (Builder, Config) {
    let mut b = Builder::default();
    #[cfg(feature = "sea-orm")]
    {
        b = b.adapter(ferris_auth::adapters::SeaOrmAdapter);
    }
    let mut keys = None;
    for name in p.split_whitespace() {
        let plugin = match name {
            "username" => username(),
            "admin" => admin(),
            "organization" => organization(p.contains("teams")),
            "passkey" => passkey(),
            "two-factor" => {
                let k = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE";
                keys = Some(
                    serde_json::json!({"active":"fixture","keys":[{"id":"fixture","key":k}]})
                        .to_string()
                        .into(),
                );
                two_factor()
            }
            "api-key" => api_key(vec![KeyConfig::Organization, KeyConfig::User]),
            "core" | "teams" => continue,
            _ => unreachable!(),
        };
        b = b.plugin(plugin).unwrap();
    }
    let c = Config {
        origin: "https://console.example.test".into(),
        factor_keyring: keys,
        turnstile: None,
    };
    (b.plugin(last_login_method()).unwrap(), c)
}

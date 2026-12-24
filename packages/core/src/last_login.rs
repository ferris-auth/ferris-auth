use std::{future::Future, pin::Pin};

/// Asynchronous cookie decision with access only to the route and method.
pub type BeforeStoreCookie =
    for<'a> fn(&'a str, &'a str) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>>;

/// Readable, non-authoritative cookie settings. Callbacks see the route only,
/// never request headers, credentials or user data.
#[derive(Clone, Debug)]
pub struct LastLoginOptions {
    pub cookie_name: String,
    pub max_age: u32,
    pub store_in_database: bool,
    pub custom_resolve_method: fn(&str) -> Option<&'static str>,
    pub before_store_cookie: fn(&str, &str) -> bool,
    pub before_store_cookie_async: Option<BeforeStoreCookie>,
}
impl Default for LastLoginOptions {
    fn default() -> Self {
        Self {
            cookie_name: "__Host-better-auth.last_used_login_method".into(),
            max_age: 2_592_000,
            store_in_database: false,
            custom_resolve_method: |_| None,
            before_store_cookie: |_, _| true,
            before_store_cookie_async: None,
        }
    }
}
impl LastLoginOptions {
    pub(crate) fn valid(&self) -> bool {
        let key = &self.cookie_name;
        (1..=128).contains(&key.len())
            && key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            && !key.eq_ignore_ascii_case("__Host-better-auth.session_token")
            && !key.to_ascii_lowercase().contains("session")
            && (1..=34_560_000).contains(&self.max_age)
    }
}
impl crate::Registry {
    pub fn stores_last_login(&self) -> bool {
        self.last_login_options()
            .is_some_and(|options| options.store_in_database)
    }
    pub fn last_login_options(&self) -> Option<&LastLoginOptions> {
        self.0.iter().find_map(|p| match p {
            crate::Plugin::LastLoginConfigured(o) => Some(o),
            _ => None,
        })
    }
}

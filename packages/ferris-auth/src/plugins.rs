pub use auth_api_key::{Issuance, KeyPolicy};
pub use auth_api_key::{KeyConfig, api_key};
use auth_core::Plugin;
pub use auth_mcp::mcp;
pub use auth_oauth_provider::oauth_provider;
pub use auth_passkey::passkey;
pub use auth_core::username::{UsernameAvailabilityOptions, UsernameValidationOrder};
pub use auth_core::username::{ImmutableUsername, UsernameDisplayOptions, UsernameWriteOptions};

/// Select validation order for the standalone availability route.
pub fn username_with_availability(options: UsernameAvailabilityOptions) -> Plugin {
    Plugin::UsernameAvailability(options)
}

/// Enable standalone password signup without issuing a session or creating membership.
pub fn username_with_signup() -> Plugin {
    Plugin::UsernameWithSignup
}

pub fn username() -> Plugin {
    Plugin::Username
}
pub use crate::auth::admin::{AdminDefaultBanDuration, AdminDefaultBanReason, AdminDefaultRole, AdminBanPolicy, AdminReadAction, AdminReadPolicy};

pub fn admin() -> Plugin {
    Plugin::Admin
}
pub fn organization(teams: bool) -> Plugin {
    Plugin::Organization { teams }
}
pub fn two_factor() -> Plugin {
    Plugin::TwoFactor
}
/// Include a labeled otpauth URI in the password-checked enrollment response.
pub fn two_factor_with_issuer(issuer: impl Into<String>) -> Plugin {
    Plugin::TwoFactorWithIssuer(issuer.into())
}
pub mod organization;
#[path = "plugins/phone-number/mod.rs"]
pub mod phone_number;
pub use phone_number::phone_number;
#[path = "plugins/last-login-method/mod.rs"]
pub(crate) mod last_login_method;
pub use last_login_method::{BeforeStoreCookie, last_login_method, last_login_method_with, LastLoginOptions, resolve_method};
#[path = "plugins/jwt/mod.rs"]
pub mod jwt;
pub use jwt::jwt;

#[path = "plugins/two-factor/generate.rs"]
mod generate;
pub use generate::{TwoFactorOptions, generate_totp};
pub use auth_core::organization::OrganizationOptions;
pub fn organization_with(options: OrganizationOptions) -> Plugin {
    Plugin::OrganizationWith(options)
}

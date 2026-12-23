pub use auth_api_key::{KeyConfig, api_key};
use auth_core::Plugin;
pub use auth_mcp::mcp;
pub use auth_oauth_provider::oauth_provider;
pub use auth_passkey::passkey;
pub fn username() -> Plugin {
    Plugin::Username
}
pub fn admin() -> Plugin {
    Plugin::Admin
}
pub fn organization(teams: bool) -> Plugin {
    Plugin::Organization { teams }
}
pub fn two_factor() -> Plugin {
    Plugin::TwoFactor
}
pub mod organization;
#[path = "plugins/phone-number/mod.rs"]
pub mod phone_number;
pub use phone_number::phone_number;
#[path = "plugins/last-login-method/mod.rs"]
pub(crate) mod last_login_method;
pub use last_login_method::last_login_method;
#[path = "plugins/jwt/mod.rs"]
mod jwt;
pub use jwt::jwt;

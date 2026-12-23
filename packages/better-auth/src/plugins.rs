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
pub fn last_login_method() -> Plugin {
    Plugin::LastLoginMethod
}
pub fn phone_number() -> Plugin {
    Plugin::PhoneNumber
}
pub fn jwt() -> Plugin {
    Plugin::Jwt
}
pub mod organization;

//! Ordered declarations. Only a validated registry can be mounted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyConfig {
    User,
    Organization,
}
impl KeyConfig {
    pub fn id(&self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Organization => "organization",
        }
    }
}
#[derive(Clone, Debug)]
pub enum Plugin {
    Username,
    UsernameWithSignup,
    UsernameAvailability(username::UsernameAvailabilityOptions),
    Admin,
    Organization { teams: bool },
    OrganizationWith(organization::OrganizationOptions),
    TwoFactor,
    TwoFactorWithIssuer(String),
    Passkey,
    ApiKey(Vec<KeyConfig>),
    LastLoginMethod,
    LastLoginConfigured(last_login::LastLoginOptions),
    PhoneNumber,
    Jwt,
    OAuthProvider { mcp: bool },
}
impl Plugin {
    pub fn id(&self) -> &'static str {
        match self {
            Self::Username | Self::UsernameWithSignup | Self::UsernameAvailability(_) => "username",
            Self::Admin => "admin",
            Self::Organization { .. } | Self::OrganizationWith(_) => "organization",
            Self::TwoFactor | Self::TwoFactorWithIssuer(_) => "two-factor",
            Self::Passkey => "passkey",
            Self::ApiKey(_) => "api-key",
            Self::LastLoginMethod | Self::LastLoginConfigured(_) => "last-login-method",
            Self::PhoneNumber => "phone-number",
            Self::Jwt => "jwt",
            Self::OAuthProvider { .. } => "oauth-provider",
        }
    }
}
#[derive(Clone, Default)]
pub struct Registry(Vec<Plugin>);
impl Registry {
    pub fn register(&mut self, p: Plugin) -> std::io::Result<()> {
        if self.has(p.id()) {
            return Err(std::io::Error::other(format!("duplicate {}", p.id())));
        }
        match &p {
            Plugin::LastLoginConfigured(o) if !o.valid() => {
                return Err(std::io::Error::other("invalid last login cookie"));
            }
            Plugin::TwoFactorWithIssuer(issuer)
                if issuer.trim().is_empty()
                    || issuer.len() > 128
                    || issuer.contains(':')
                    || issuer.chars().any(char::is_control) =>
            {
                return Err(std::io::Error::other("invalid TOTP issuer"));
            }
            Plugin::ApiKey(keys)
                if keys.is_empty()
                    || keys.iter().enumerate().any(|(i, k)| keys[..i].contains(k)) =>
            {
                return Err(std::io::Error::other("missing or duplicate key config"));
            }
            Plugin::OAuthProvider { .. } if !self.has("jwt") => {
                return Err(std::io::Error::other("Register jwt before oauth-provider"));
            }
            Plugin::Jwt if !cfg!(feature = "protocol") => {
                return Err(std::io::ErrorKind::Unsupported.into());
            }
            Plugin::PhoneNumber => {
                return Err(std::io::Error::new(std::io::ErrorKind::Unsupported, p.id()));
            }
            _ => {}
        }
        self.0.push(p);
        Ok(())
    }
    pub fn ids(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.0.iter().map(Plugin::id)
    }
    pub fn has(&self, id: &str) -> bool {
        self.ids().any(|v| v == id)
    }
    pub fn totp_issuer(&self) -> Option<&str> {
        self.0.iter().find_map(|p| match p {
            Plugin::TwoFactorWithIssuer(s) => Some(s.as_str()),
            _ => None,
        })
    }
    pub fn mcp(&self) -> bool {
        self.0
            .iter()
            .any(|p| matches!(p, Plugin::OAuthProvider { mcp: true }))
    }
    pub fn key(&self, id: &str) -> bool {
        self.0
            .iter()
            .any(|p| matches!(p,Plugin::ApiKey(keys) if keys.iter().any(|k|k.id()==id)))
    }
}
pub mod storage;

#[cfg(feature = "postgres")]
pub mod transport;
pub mod last_login;
pub mod username;
pub mod organization;

#[cfg(feature = "connection")]
pub mod connection;

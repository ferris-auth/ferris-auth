//! Configuration for standalone username routes.
use crate::{Plugin, Registry};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsernameValidationOrder {
    BeforeNormalization,
    AfterNormalization,
}

/// The normalizer supplies a candidate for the existing canonical username lookup.
/// It is used only by the standalone availability route. Existing account writes,
/// sign-in and managed host policies retain their own rules.
#[derive(Clone, Copy, Debug)]
pub struct UsernameAvailabilityOptions {
    pub normalize: fn(&str) -> String,
    pub validation_order: UsernameValidationOrder,
}

impl Registry {
    pub fn username_signup(&self) -> bool {
        self.0.iter().any(|plugin| matches!(plugin, Plugin::UsernameWithSignup))
    }

    pub fn username_availability(&self) -> Option<UsernameAvailabilityOptions> {
        self.0.iter().find_map(|plugin| match plugin {
            Plugin::UsernameAvailability(options) => Some(*options),
            _ => None,
        })
    }
}

/// Optional username write normalization for standalone routers via `axum::Extension`.
/// The stored name still has to fit the canonical namespace used by sign-in.
#[derive(Clone, Copy)]
pub struct UsernameWriteOptions {
    pub normalize: fn(&str) -> String,
    pub validation_order: UsernameValidationOrder,
}

/// Prevent changing an existing username on standalone self-update.
/// Install with `axum::Extension`. Display-name changes remain allowed.
#[derive(Clone, Copy, Debug)]
pub struct ImmutableUsername;

/// Optional standalone display-name normalization and validation.
/// Install with `axum::Extension`; the server still bounds stored data.
#[derive(Clone, Copy)]
pub struct UsernameDisplayOptions {
    pub normalize: fn(&str) -> String,
    pub validate: fn(&str) -> bool,
    pub validation_order: UsernameValidationOrder,
}

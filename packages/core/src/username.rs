//! Configuration for standalone username availability checks.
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
    pub fn username_availability(&self) -> Option<UsernameAvailabilityOptions> {
        self.0.iter().find_map(|plugin| match plugin {
            Plugin::UsernameAvailability(options) => Some(*options),
            _ => None,
        })
    }
}

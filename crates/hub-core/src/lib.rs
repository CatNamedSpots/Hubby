//! Desktop-independent settings and synchronous, best-effort diagnostics.
//! No persistence, background work or subscriber installation.

mod diagnostics;
mod settings;

pub use diagnostics::{CorrelationId, Outcome, emit};
pub use settings::{Preferences, Settings, SettingsError};

/// Stable failure identity, independent of display text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Code {
    InvalidPreference,
    #[cfg(test)]
    SyntheticFault,
}

impl Code {
    fn class(self) -> Class {
        match self {
            Self::InvalidPreference => Class::InvalidInput,
            #[cfg(test)]
            Self::SyntheticFault => Class::RecoveryRequired,
        }
    }
}

/// Failure categories used to select recovery behaviour.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Class {
    InvalidInput,
    Cancellation,
    Transient,
    Permanent,
    RecoveryRequired,
}

/// Operations permitted in reports and diagnostics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    ValidateSettings,
    OpenProfile,
    PreserveProfile,
    CloseProfile,
}

/// A permitted user response to a failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Correct,
}

/// Owned safe projection. Actions are ordered and no cause crosses this boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    pub code: Code,
    pub class: Class,
    pub operation: Operation,
    pub actions: Vec<Action>,
}

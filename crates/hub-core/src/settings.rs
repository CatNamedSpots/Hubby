use crate::{Action, Code, Operation, Report};

/// Immutable session snapshot. Use the default only for a fresh profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Preferences {
    max_refreshes: u8,
}

impl Default for Preferences {
    fn default() -> Self {
        Self { max_refreshes: 3 }
    }
}

impl Preferences {
    /// Reject values outside 1–3, including malformed stored values.
    pub fn validate(max_refreshes: i64) -> Result<Self, SettingsError> {
        if !(1..=3).contains(&max_refreshes) {
            return Err(SettingsError::InvalidPreference);
        }
        Ok(Self {
            max_refreshes: max_refreshes as u8,
        })
    }

    /// Maximum simultaneous refreshes across all triggers.
    pub fn max_refreshes(&self) -> u8 {
        self.max_refreshes
    }
}

/// Sole writer for one in-memory session.
pub struct Settings {
    current: Preferences,
}

impl Settings {
    /// Start with an already validated snapshot.
    pub fn new(initial: Preferences) -> Self {
        Self { current: initial }
    }

    /// Return an independent copy of the current preferences.
    pub fn snapshot(&self) -> Preferences {
        self.current
    }

    /// Publish a validated edit, retaining the current value on failure.
    pub fn replace(&mut self, candidate: i64) -> Result<Preferences, SettingsError> {
        self.current = Preferences::validate(candidate)?;
        Ok(self.current)
    }
}

/// Validation failure without the untrusted input.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("invalid preference")]
    InvalidPreference,
}

impl SettingsError {
    /// Select a safe report by variant, without formatting the error.
    pub fn report(&self) -> Report {
        match self {
            Self::InvalidPreference => Report {
                code: Code::InvalidPreference,
                class: Code::InvalidPreference.class(),
                operation: Operation::ValidateSettings,
                actions: vec![Action::Correct],
            },
        }
    }
}

use crate::{Class, Code, Operation};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tracing::Level;

/// Opaque process-local identifier. Reuse only within one operation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct CorrelationId(u64);

impl CorrelationId {
    /// Allocate a distinct ID. No application state is synchronized by this counter.
    pub fn next() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// Only a closed code can accompany a failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Success,
    Failure(Code),
}

/// Emit synchronously to the caller's subscriber, which owns filtering and delivery.
/// No subscriber is required. Debug detail uses the same restricted fields.
pub fn emit(operation: Operation, id: CorrelationId, elapsed: Duration, outcome: Outcome) {
    let class = match outcome {
        Outcome::Success => None,
        Outcome::Failure(code) => Some(code.class()),
    };
    let operation = match operation {
        Operation::ValidateSettings => "validateSettings",
        Operation::OpenProfile => "openProfile",
        Operation::PreserveProfile => "preserveProfile",
        Operation::CloseProfile => "closeProfile",
    };
    let outcome = match outcome {
        Outcome::Success => "success",
        Outcome::Failure(Code::InvalidPreference) => "invalidPreference",
        #[cfg(test)]
        Outcome::Failure(Code::SyntheticFault) => "syntheticFault",
    };
    macro_rules! event {
        ($level:expr) => {
            tracing::event!(name: "operation", target: "hub_core", $level,
                operation, correlationId = id.0, elapsedMs = elapsed.as_millis(), outcome)
        };
    }
    match class {
        None | Some(Class::Cancellation) => event!(Level::INFO),
        Some(Class::InvalidInput | Class::Transient) => event!(Level::WARN),
        Some(Class::Permanent | Class::RecoveryRequired) => event!(Level::ERROR),
    }
    event!(Level::DEBUG);
}

#[cfg(test)]
mod tests;

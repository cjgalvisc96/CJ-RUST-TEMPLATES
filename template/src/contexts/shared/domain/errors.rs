//! The error every bounded context speaks.

use std::error::Error;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    /// A value object or entity invariant was violated.
    #[error("{0}")]
    Validation(String),

    #[error("{entity} not found: {id}")]
    NotFound { entity: &'static str, id: String },

    /// An operation conflicts with an existing aggregate (e.g. uniqueness).
    #[error("{0}")]
    Conflict(String),

    /// An adapter behind a port failed (database down, timeout…). Not a business outcome:
    /// the cause is logged, never shown to a client.
    #[error("unexpected failure: {0}")]
    Unexpected(#[source] Box<dyn Error + Send + Sync>),
}

impl DomainError {
    /// Wrap the failure of an adapter.
    pub fn unexpected(cause: impl Into<Box<dyn Error + Send + Sync>>) -> Self {
        Self::Unexpected(cause.into())
    }

    /// The error and everything that caused it, for the logs.
    #[must_use]
    pub fn report(&self) -> String {
        let mut report = self.to_string();
        // `Unexpected` already prints its direct cause.
        let mut cause = self.source().and_then(Error::source);
        while let Some(error) = cause {
            report = format!("{report}: {error}");
            cause = error.source();
        }
        report
    }
}

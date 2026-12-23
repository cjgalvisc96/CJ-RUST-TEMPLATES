//! Maps domain errors to HTTP — framework-agnostic.

use serde::Serialize;
use utoipa::ToSchema;

use crate::contexts::shared::domain::errors::DomainError;

#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct ErrorBody {
    /// Stable code for programs.
    #[schema(value_type = String, example = "not_found")]
    pub error: &'static str,
    /// Explanation for people.
    pub detail: String,
}

/// The `(status, body)` an API must answer with for a domain error.
#[must_use]
pub fn to_http_error(error: &DomainError) -> (u16, ErrorBody) {
    let (status, code) = match error {
        DomainError::NotFound { .. } => (404, "not_found"),
        DomainError::Conflict(_) => (409, "conflict"),
        DomainError::Validation(_) => (422, "validation_error"),
        DomainError::Unexpected(_) => {
            tracing::error!(error = error.report(), "request.failed");
            (500, "internal_error")
        }
    };
    let detail = match error {
        DomainError::Unexpected(_) => "Internal server error".to_owned(),
        error => error.to_string(),
    };
    (
        status,
        ErrorBody {
            error: code,
            detail,
        },
    )
}

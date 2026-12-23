//! Turns raw input into validated request models — framework-agnostic.

use serde::de::DeserializeOwned;
use validator::Validate;

use crate::contexts::shared::domain::errors::DomainError;

/// Parse and validate a JSON body.
pub fn from_json<T: DeserializeOwned + Validate>(body: &[u8]) -> Result<T, DomainError> {
    validated(serde_json::from_slice(body))
}

/// Parse and validate a query string.
pub fn from_query<T: DeserializeOwned + Validate>(query: &str) -> Result<T, DomainError> {
    validated(serde_urlencoded::from_str(query))
}

fn validated<T: Validate>(parsed: Result<T, impl ToString>) -> Result<T, DomainError> {
    let value = parsed.map_err(|error| DomainError::Validation(error.to_string()))?;
    value
        .validate()
        .map_err(|errors| DomainError::Validation(errors.to_string()))?;
    Ok(value)
}

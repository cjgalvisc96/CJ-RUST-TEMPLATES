//! What can go wrong with a dummy, in the vocabulary of the shared `DomainError`.

use crate::contexts::shared::domain::errors::DomainError;

#[must_use]
pub fn dummy_not_found(id: &str) -> DomainError {
    DomainError::NotFound {
        entity: "Dummy",
        id: id.to_owned(),
    }
}

#[must_use]
pub fn empty_dummy_name() -> DomainError {
    DomainError::Validation("Dummy name must not be empty".to_owned())
}

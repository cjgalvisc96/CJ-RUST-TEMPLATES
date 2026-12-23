use async_trait::async_trait;

use crate::contexts::{
    dummy::domain::entities::{Dummy, DummyId},
    shared::domain::errors::DomainError,
};

/// Port: persistence of Dummy aggregates. Deleted dummies are invisible to every method.
#[async_trait]
pub trait DummyRepository: Send + Sync {
    async fn add(&self, dummy: &Dummy) -> Result<(), DomainError>;

    async fn get(&self, id: &DummyId) -> Result<Option<Dummy>, DomainError>;

    /// Oldest first.
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Dummy>, DomainError>;

    async fn count(&self) -> Result<u64, DomainError>;

    /// Fails with `NotFound` when the dummy is missing or deleted.
    async fn update(&self, dummy: &Dummy) -> Result<(), DomainError>;

    /// Soft-delete; deleting a missing or already deleted dummy does nothing.
    async fn delete(&self, id: &DummyId) -> Result<(), DomainError>;
}

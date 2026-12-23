//! Contract of the dummy context — everything another context may know about it.
//!
//! Like a `.proto` file: the messages that cross the boundary and the operations on offer.
//! The dummy context implements it; consumers depend on this module only, never on
//! `contexts::dummy`.

use async_trait::async_trait;

use crate::contexts::shared::domain::errors::DomainError;

/// Message: the public view of a dummy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DummySummary {
    pub id: String,
    pub name: String,
}

/// Service: what other contexts may ask the dummy context.
#[async_trait]
pub trait DummyService: Send + Sync {
    /// The dummy with that id, or `None` when there is none.
    async fn get_dummy(&self, dummy_id: &str) -> Result<Option<DummySummary>, DomainError>;
}

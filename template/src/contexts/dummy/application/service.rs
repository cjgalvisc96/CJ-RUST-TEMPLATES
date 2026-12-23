//! The dummy context's side of its contract (`contexts/shared/contracts/dummy.rs`).

use std::sync::Arc;

use async_trait::async_trait;

use crate::contexts::{
    dummy::domain::repositories::DummyRepository,
    shared::{
        contracts::dummy::{DummyService, DummySummary},
        domain::errors::DomainError,
    },
};

pub struct DummyContractService {
    repository: Arc<dyn DummyRepository>,
}

impl DummyContractService {
    pub fn new(repository: Arc<dyn DummyRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl DummyService for DummyContractService {
    async fn get_dummy(&self, dummy_id: &str) -> Result<Option<DummySummary>, DomainError> {
        let dummy = self.repository.get(&dummy_id.parse()?).await?;
        Ok(dummy.map(|dummy| DummySummary {
            id: dummy.id().to_string(),
            name: dummy.name().to_owned(),
        }))
    }
}

//! Read use cases: one struct per query, each with a single `execute`.

use std::sync::Arc;

use crate::contexts::{
    dummy::{
        application::{dto::DummyOutput, lookup::get_dummy},
        domain::repositories::DummyRepository,
    },
    shared::{application::pagination::Page, domain::errors::DomainError},
};

pub struct GetDummyQuery {
    repository: Arc<dyn DummyRepository>,
}

impl GetDummyQuery {
    pub fn new(repository: Arc<dyn DummyRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, dummy_id: &str) -> Result<DummyOutput, DomainError> {
        let dummy = get_dummy(self.repository.as_ref(), dummy_id).await?;
        Ok(DummyOutput::from(&dummy))
    }
}

pub struct ListDummiesQuery {
    repository: Arc<dyn DummyRepository>,
}

impl ListDummiesQuery {
    pub fn new(repository: Arc<dyn DummyRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, limit: u32, offset: u32) -> Result<Page<DummyOutput>, DomainError> {
        let dummies = self.repository.list(limit, offset).await?;
        Ok(Page {
            items: dummies.iter().map(DummyOutput::from).collect(),
            total: self.repository.count().await?,
            limit,
            offset,
        })
    }
}

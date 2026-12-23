//! Write use cases: one struct per command, each with a single `execute`.

use std::sync::Arc;

use tracing::info;

use crate::contexts::{
    dummy::{
        application::{
            dto::{CreateDummyInput, DummyOutput, UpdateDummyInput},
            lookup::get_dummy,
        },
        domain::{entities::Dummy, repositories::DummyRepository},
    },
    shared::domain::{errors::DomainError, events::EventPublisher},
};

pub struct CreateDummyCommand {
    repository: Arc<dyn DummyRepository>,
    publisher: Arc<dyn EventPublisher>,
}

impl CreateDummyCommand {
    pub fn new(repository: Arc<dyn DummyRepository>, publisher: Arc<dyn EventPublisher>) -> Self {
        Self {
            repository,
            publisher,
        }
    }

    pub async fn execute(&self, input: CreateDummyInput) -> Result<DummyOutput, DomainError> {
        let mut dummy = Dummy::create(&input.name, &input.description)?;
        self.repository.add(&dummy).await?;
        self.publisher.publish_all(dummy.pull_events()).await?;
        info!(dummy_id = %dummy.id(), "dummy.created");
        Ok(DummyOutput::from(&dummy))
    }
}

pub struct UpdateDummyCommand {
    repository: Arc<dyn DummyRepository>,
}

impl UpdateDummyCommand {
    pub fn new(repository: Arc<dyn DummyRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        dummy_id: &str,
        input: UpdateDummyInput,
    ) -> Result<DummyOutput, DomainError> {
        let mut dummy = get_dummy(self.repository.as_ref(), dummy_id).await?;
        dummy.update_details(input.name.as_deref(), input.description.as_deref())?;
        self.repository.update(&dummy).await?;
        info!(dummy_id, "dummy.updated");
        Ok(DummyOutput::from(&dummy))
    }
}

pub struct DeleteDummyCommand {
    repository: Arc<dyn DummyRepository>,
}

impl DeleteDummyCommand {
    pub fn new(repository: Arc<dyn DummyRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, dummy_id: &str) -> Result<(), DomainError> {
        let dummy = get_dummy(self.repository.as_ref(), dummy_id).await?;
        self.repository.delete(dummy.id()).await?;
        info!(dummy_id, "dummy.deleted");
        Ok(())
    }
}

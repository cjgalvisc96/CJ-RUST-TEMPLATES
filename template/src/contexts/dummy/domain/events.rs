use crate::contexts::shared::domain::events::{DomainEvent, EventMetadata};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DummyCreated {
    pub metadata: EventMetadata,
    pub dummy_id: String,
    pub dummy_name: String,
}

impl DomainEvent for DummyCreated {
    fn name(&self) -> &'static str {
        "DummyCreated"
    }

    fn metadata(&self) -> &EventMetadata {
        &self.metadata
    }
}

//! Domain events and the port that publishes them.

use std::{any::Any, fmt::Debug};

use async_trait::async_trait;
use jiff::Timestamp;
use uuid::Uuid;

use crate::contexts::shared::domain::errors::DomainError;

/// What every event carries besides its own payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventMetadata {
    pub event_id: Uuid,
    pub occurred_at: Timestamp,
}

impl EventMetadata {
    #[must_use]
    pub fn now() -> Self {
        Self {
            event_id: Uuid::new_v4(),
            occurred_at: Timestamp::now(),
        }
    }
}

/// A fact that happened in the domain. Subscribers downcast it (`Any`) to read its payload.
pub trait DomainEvent: Any + Debug + Send + Sync {
    fn name(&self) -> &'static str;
    fn metadata(&self) -> &EventMetadata;
}

/// Port: publishes domain events to whoever subscribed.
#[async_trait]
pub trait EventPublisher: Send + Sync {
    async fn publish_all(&self, events: Vec<Box<dyn DomainEvent>>) -> Result<(), DomainError>;
}

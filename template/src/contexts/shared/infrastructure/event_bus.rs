//! In-memory implementation of the `EventPublisher` port.

use std::{collections::HashMap, sync::Arc};

use async_trait::async_trait;
use tracing::info;

use crate::contexts::shared::domain::{
    errors::DomainError,
    events::{DomainEvent, EventPublisher},
};

#[async_trait]
pub trait EventHandler: Send + Sync {
    async fn handle(&self, event: &dyn DomainEvent) -> Result<(), DomainError>;
}

/// Runs the handlers in the publisher's own transaction: a failing handler undoes the operation.
#[derive(Default)]
pub struct InMemoryEventPublisher {
    handlers: HashMap<&'static str, Vec<Arc<dyn EventHandler>>>,
}

impl InMemoryEventPublisher {
    /// Call `handler` for every event with that name. Subscriptions are made while wiring.
    #[must_use]
    pub fn subscribe(mut self, event_name: &'static str, handler: Arc<dyn EventHandler>) -> Self {
        self.handlers.entry(event_name).or_default().push(handler);
        self
    }
}

#[async_trait]
impl EventPublisher for InMemoryEventPublisher {
    async fn publish_all(&self, events: Vec<Box<dyn DomainEvent>>) -> Result<(), DomainError> {
        for event in events {
            info!(event = event.name(), event_id = %event.metadata().event_id, "domain_event");
            for handler in self.handlers.get(event.name()).into_iter().flatten() {
                handler.handle(event.as_ref()).await?;
            }
        }
        Ok(())
    }
}

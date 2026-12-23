//! Dummy aggregate — pure Rust: no database, no framework.

use crate::contexts::{
    dummy::domain::{errors::empty_dummy_name, events::DummyCreated},
    shared::domain::{
        entities::{Entity, EntityId, PendingEvents},
        errors::DomainError,
        events::{DomainEvent, EventMetadata},
    },
};

/// Identity of a Dummy aggregate: `dummy-<uuid>`.
pub type DummyId = EntityId<Dummy>;

/// Aggregate root: a named thing with a description.
#[derive(Debug)]
pub struct Dummy {
    id: DummyId,
    name: String,
    description: String,
    events: PendingEvents,
}

impl Entity for Dummy {
    const PREFIX: &'static str = "dummy";
}

impl Dummy {
    /// A brand-new dummy.
    pub fn create(name: &str, description: &str) -> Result<Self, DomainError> {
        let mut dummy = Self::restore(DummyId::generate(), name, description)?;
        dummy.events.record(DummyCreated {
            metadata: EventMetadata::now(),
            dummy_id: dummy.id.to_string(),
            dummy_name: dummy.name.clone(),
        });
        Ok(dummy)
    }

    /// An existing dummy, as a repository read it.
    pub fn restore(id: DummyId, name: &str, description: &str) -> Result<Self, DomainError> {
        Ok(Self {
            id,
            name: clean_name(name)?,
            description: description.to_owned(),
            events: PendingEvents::default(),
        })
    }

    pub fn update_details(
        &mut self,
        name: Option<&str>,
        description: Option<&str>,
    ) -> Result<(), DomainError> {
        if let Some(name) = name {
            self.name = clean_name(name)?;
        }
        if let Some(description) = description {
            description.clone_into(&mut self.description);
        }
        Ok(())
    }

    #[must_use]
    pub fn id(&self) -> &DummyId {
        &self.id
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn pull_events(&mut self) -> Vec<Box<dyn DomainEvent>> {
        self.events.pull()
    }
}

fn clean_name(name: &str) -> Result<String, DomainError> {
    match name.trim() {
        "" => Err(empty_dummy_name()),
        name => Ok(name.to_owned()),
    }
}

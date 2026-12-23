//! Inputs and outputs of the dummy use cases — the application boundary.

use crate::contexts::dummy::domain::entities::Dummy;

#[derive(Debug, Clone)]
pub struct CreateDummyInput {
    pub name: String,
    pub description: String,
}

/// `None` leaves a field as it is.
#[derive(Debug, Clone, Default)]
pub struct UpdateDummyInput {
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DummyOutput {
    pub id: String,
    pub name: String,
    pub description: String,
}

impl From<&Dummy> for DummyOutput {
    fn from(dummy: &Dummy) -> Self {
        Self {
            id: dummy.id().to_string(),
            name: dummy.name().to_owned(),
            description: dummy.description().to_owned(),
        }
    }
}

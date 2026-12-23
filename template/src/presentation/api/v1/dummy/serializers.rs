use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::contexts::dummy::application::dto::{CreateDummyInput, DummyOutput, UpdateDummyInput};

#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct CreateDummyRequest {
    #[validate(length(min = 1, max = 200))]
    #[schema(min_length = 1, max_length = 200, example = "Widget")]
    pub name: String,
    #[serde(default)]
    pub description: String,
}

impl From<CreateDummyRequest> for CreateDummyInput {
    fn from(request: CreateDummyRequest) -> Self {
        Self {
            name: request.name,
            description: request.description,
        }
    }
}

/// Fields left out keep their value.
#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct UpdateDummyRequest {
    #[validate(length(min = 1, max = 200))]
    #[schema(min_length = 1, max_length = 200, example = "Gadget")]
    pub name: Option<String>,
    pub description: Option<String>,
}

impl From<UpdateDummyRequest> for UpdateDummyInput {
    fn from(request: UpdateDummyRequest) -> Self {
        Self {
            name: request.name,
            description: request.description,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DummyResponse {
    #[schema(example = "dummy-3f2a9c1e-5b7d-4e8a-9c0b-1d2e3f4a5b6c")]
    pub id: String,
    pub name: String,
    pub description: String,
}

impl From<DummyOutput> for DummyResponse {
    fn from(output: DummyOutput) -> Self {
        Self {
            id: output.id,
            name: output.name,
            description: output.description,
        }
    }
}

//! Read use cases of authentication.

use std::sync::Arc;

use crate::contexts::{
    auth::{application::dto::UserOutput, domain::repositories::UserRepository},
    shared::domain::errors::DomainError,
};

pub struct GetUserQuery {
    repository: Arc<dyn UserRepository>,
}

impl GetUserQuery {
    pub fn new(repository: Arc<dyn UserRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, user_id: &str) -> Result<UserOutput, DomainError> {
        let user = self.repository.get(&user_id.parse()?).await?;
        user.as_ref().map(UserOutput::from).ok_or_else(|| {
            DomainError::Unauthenticated("This user no longer exists".to_owned())
        })
    }
}

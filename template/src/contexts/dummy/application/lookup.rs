use crate::contexts::{
    dummy::domain::{entities::Dummy, errors::dummy_not_found, repositories::DummyRepository},
    shared::domain::errors::DomainError,
};

/// Load a dummy by its id, or fail with the domain's not-found error.
pub(super) async fn get_dummy(
    repository: &dyn DummyRepository,
    dummy_id: &str,
) -> Result<Dummy, DomainError> {
    repository
        .get(&dummy_id.parse()?)
        .await?
        .ok_or_else(|| dummy_not_found(dummy_id))
}

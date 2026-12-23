//! What the rest of the application expects from an authorization engine.

use crate::contexts::shared::{authorization::domain::entities::Role, domain::errors::DomainError};

pub trait Authorizer: Send + Sync {
    /// Fails with `PermissionDenied` unless the role grants the permission.
    fn require(&self, role: Role, permission: &str) -> Result<(), DomainError>;
}

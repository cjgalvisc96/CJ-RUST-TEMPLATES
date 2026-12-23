//! What the use cases need from the outside: hashing passwords and issuing tokens.

use async_trait::async_trait;

use crate::contexts::shared::{
    auth::{
        application::dto::{Principal, TokenPair},
        domain::entities::User,
    },
    domain::errors::DomainError,
};

#[async_trait]
pub trait PasswordHasher: Send + Sync {
    async fn hash(&self, password: &str) -> Result<String, DomainError>;

    /// Whether they match. `None` (no such user) takes as long as a wrong password.
    async fn verify(&self, password: &str, hash: Option<&str>) -> Result<bool, DomainError>;
}

pub trait TokenService: Send + Sync {
    fn issue(&self, user: &User) -> Result<TokenPair, DomainError>;

    /// Who the token belongs to; `Unauthenticated` when it is not valid.
    fn verify_access(&self, token: &str) -> Result<Principal, DomainError>;

    /// The id of the user it belongs to; `Unauthenticated` when it is not valid.
    fn verify_refresh(&self, token: &str) -> Result<String, DomainError>;
}

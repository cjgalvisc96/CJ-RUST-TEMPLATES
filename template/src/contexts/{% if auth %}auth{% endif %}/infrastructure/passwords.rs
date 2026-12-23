//! Password hashing with Argon2id, on the library's recommended settings.

use std::{
    sync::{Arc, LazyLock},
    thread::available_parallelism,
};

use argon2::{Argon2, PasswordHash, PasswordHasher as _, PasswordVerifier as _};
use async_trait::async_trait;
use tokio::{sync::Semaphore, task::spawn_blocking};

use crate::contexts::{
    auth::application::ports::PasswordHasher, shared::domain::errors::DomainError,
};

/// Hashing is slow and takes 19 MiB on purpose: it runs on its own threads, so it does not hold up
/// other requests, and never more at once than there are processors.
pub struct Argon2PasswordHasher {
    slots: Arc<Semaphore>,
}

impl Default for Argon2PasswordHasher {
    fn default() -> Self {
        let processors = available_parallelism().map_or(1, usize::from);
        Self {
            slots: Arc::new(Semaphore::new(processors)),
        }
    }
}

impl Argon2PasswordHasher {
    async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> Result<T, DomainError> + Send + 'static,
    ) -> Result<T, DomainError> {
        let slot = Arc::clone(&self.slots).acquire_owned().await;
        let slot = slot.map_err(DomainError::unexpected)?;
        spawn_blocking(move || {
            let _slot = slot;
            work()
        })
        .await
        .map_err(DomainError::unexpected)?
    }
}

fn hash(password: &str) -> Result<String, DomainError> {
    let hash = Argon2::default().hash_password(password.as_bytes());
    Ok(hash.map_err(DomainError::unexpected)?.to_string())
}

/// What a password is compared with when there is no such user.
static NOBODY: LazyLock<String> =
    LazyLock::new(|| hash("nobody has this password").unwrap_or_default());

#[async_trait]
impl PasswordHasher for Argon2PasswordHasher {
    async fn hash(&self, password: &str) -> Result<String, DomainError> {
        let password = password.to_owned();
        self.run(move || hash(&password)).await
    }

    async fn verify(&self, password: &str, hash: Option<&str>) -> Result<bool, DomainError> {
        let (password, hash) = (password.to_owned(), hash.map(str::to_owned));
        self.run(move || {
            let expected = hash.as_deref().unwrap_or(&NOBODY);
            let expected = PasswordHash::new(expected).map_err(DomainError::unexpected)?;
            let matches = Argon2::default().verify_password(password.as_bytes(), &expected);
            Ok(hash.is_some() && matches.is_ok())
        })
        .await
    }
}

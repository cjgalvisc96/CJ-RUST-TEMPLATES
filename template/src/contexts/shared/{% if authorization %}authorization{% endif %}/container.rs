//! Wires authorization.

use std::sync::Arc;

use crate::contexts::shared::authorization::{
    application::ports::Authorizer, infrastructure::rbac::RbacAuthorizer,
};

pub struct AuthorizationContainer {
    pub authorizer: Arc<dyn Authorizer>,
}

impl Default for AuthorizationContainer {
    fn default() -> Self {
        Self {
            authorizer: Arc::new(RbacAuthorizer),
        }
    }
}

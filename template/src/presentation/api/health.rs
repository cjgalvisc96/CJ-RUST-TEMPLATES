//! Dependency health check backing `GET /health` — framework-agnostic.

use serde::Serialize;
use utoipa::ToSchema;

use crate::platform::container::ApplicationContainer;

#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct Health {
    /// `ok` or `degraded`.
    #[schema(value_type = String)]
    pub status: &'static str,
    pub checks: Checks,
}

#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct Checks {
    /// `ok` or `error`; the cause is in the logs.
    #[schema(value_type = String)]
    pub database: &'static str,
}

/// The `(status, body)` of the health endpoint: `503` when a dependency is down.
pub async fn check_health(container: &ApplicationContainer) -> (u16, Health) {
    match container.shared.database.ping().await {
        Ok(()) => (
            200,
            Health {
                status: "ok",
                checks: Checks { database: "ok" },
            },
        ),
        Err(error) => {
            tracing::error!(error = error.report(), "health.database_down");
            (
                503,
                Health {
                    status: "degraded",
                    checks: Checks { database: "error" },
                },
            )
        }
    }
}

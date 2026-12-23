//! The OpenAPI document and the Swagger UI that shows it (`/docs/`) — framework-agnostic.

use std::sync::{Arc, LazyLock};

use utoipa::OpenApi;
use utoipa_swagger_ui::Config;

use crate::presentation::api::{app, v1::dummy::routes as dummies};

pub const OPENAPI_PATH: &str = "/openapi.json";
pub const DOCS_PATH: &str = "/docs/";

#[derive(OpenApi)]
#[openapi(paths(
    app::health,
    dummies::create_dummy,
    dummies::list_dummies,
    dummies::get_dummy,
    dummies::update_dummy,
    dummies::delete_dummy,
))]
pub struct ApiDoc;

static SWAGGER: LazyLock<Arc<Config<'static>>> =
    LazyLock::new(|| Arc::new(Config::from(OPENAPI_PATH)));

/// A file of the Swagger UI: `(content type, contents)`. The empty path is its index page.
#[must_use]
pub fn swagger_file(path: &str) -> Option<(String, Vec<u8>)> {
    let file = utoipa_swagger_ui::serve(path, Arc::clone(&SWAGGER)).ok()??;
    Some((file.content_type, file.bytes.into_owned()))
}

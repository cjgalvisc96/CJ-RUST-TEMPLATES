//! Bounded contexts. They never import each other: they talk through `shared::contracts`.

pub mod dummy;
pub mod shared;

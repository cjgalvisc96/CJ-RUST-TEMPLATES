//! Building blocks of aggregates — pure Rust.

use std::{fmt, marker::PhantomData, str::FromStr};

use uuid::Uuid;

use crate::contexts::shared::domain::{errors::DomainError, events::DomainEvent};

/// Something with an identity of the form `<PREFIX>-<uuid>`.
pub trait Entity {
    const PREFIX: &'static str;
}

/// The immutable identity of an `E`, e.g. `dummy-3f2a9c1e-…`.
///
/// An id says what it identifies, and the id of one aggregate is never accepted as another's:
/// the compiler rejects it in code, and parsing rejects it in input. The UUID is a version 7, which
/// grows with time: rows created at the same instant keep their order.
#[derive(Debug)]
pub struct EntityId<E> {
    value: String,
    entity: PhantomData<fn() -> E>,
}

impl<E: Entity> EntityId<E> {
    #[must_use]
    pub fn generate() -> Self {
        Self::from_value(format!("{}-{}", E::PREFIX, Uuid::now_v7()))
    }

    fn from_value(value: String) -> Self {
        Self {
            value,
            entity: PhantomData,
        }
    }
}

impl<E> EntityId<E> {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.value
    }
}

// Written by hand: derived, they would ask `E` itself to be cloneable and comparable.
impl<E> Clone for EntityId<E> {
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
            entity: PhantomData,
        }
    }
}

impl<E> PartialEq for EntityId<E> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<E> Eq for EntityId<E> {}

impl<E: Entity> FromStr for EntityId<E> {
    type Err = DomainError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        raw.strip_prefix(E::PREFIX)
            .and_then(|rest| rest.strip_prefix('-'))
            // Only the canonical spelling: one aggregate has exactly one id.
            .filter(|suffix| Uuid::parse_str(suffix).is_ok_and(|id| id.to_string() == *suffix))
            .map(|_| Self::from_value(raw.to_owned()))
            .ok_or_else(|| DomainError::Validation(format!("Invalid {} id: {raw:?}", E::PREFIX)))
    }
}

impl<E> fmt::Display for EntityId<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.value)
    }
}

/// The events an aggregate recorded, waiting to be published.
#[derive(Debug, Default)]
pub struct PendingEvents(Vec<Box<dyn DomainEvent>>);

impl PendingEvents {
    pub fn record(&mut self, event: impl DomainEvent) {
        self.0.push(Box::new(event));
    }

    /// Hand over the recorded events, leaving none behind.
    pub fn pull(&mut self) -> Vec<Box<dyn DomainEvent>> {
        std::mem::take(&mut self.0)
    }
}

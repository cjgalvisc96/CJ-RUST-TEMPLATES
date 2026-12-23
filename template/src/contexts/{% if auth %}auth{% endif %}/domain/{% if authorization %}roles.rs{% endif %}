//! Roles and what each of them may do — pure Rust.

use std::{fmt, str::FromStr};

use crate::contexts::shared::domain::errors::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Admin,
    /// What a new user gets.
    Member,
}

impl Role {
    pub const ALL: [Self; 2] = [Self::Admin, Self::Member];

    /// A permission is `<what>:<action>`; `*` grants every one. This is the single place that says
    /// who may do what: add the permissions of a new bounded context here.
    #[must_use]
    pub fn permissions(self) -> &'static [&'static str] {
        match self {
            Self::Admin => &["*"],
            Self::Member => &["dummies:read", "dummies:write"],
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Member => "member",
        }
    }
}

impl fmt::Display for Role {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Role {
    type Err = DomainError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|role| role.as_str() == raw)
            .ok_or_else(|| {
                let known = Self::ALL.map(Self::as_str).join(", ");
                DomainError::Validation(format!("Unknown role {raw:?}: use one of {known}"))
            })
    }
}

// SPDX-License-Identifier: AGPL-3.0-or-later
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use uuid::Uuid;

use crate::KernelError;

/// A typed identifier backed by a UUID. New ids are version 7 (time-ordered, ADR-011).
/// `Id<Company>` and `Id<Invoice>` are different types, so they cannot be mixed up.
pub struct Id<T> {
    value: Uuid,
    marker: PhantomData<fn() -> T>,
}

impl<T> Id<T> {
    /// A new time-ordered (v7) id.
    #[must_use]
    pub fn new() -> Self {
        Self::from_uuid(Uuid::now_v7())
    }

    /// Wrap an existing UUID, e.g. one read from the database.
    #[must_use]
    pub const fn from_uuid(value: Uuid) -> Self {
        Self {
            value,
            marker: PhantomData,
        }
    }

    #[must_use]
    pub const fn as_uuid(&self) -> Uuid {
        self.value
    }

    /// Change the marker type, for the rare case where two entities share an id (1:1 extensions).
    #[must_use]
    pub const fn cast<U>(self) -> Id<U> {
        Id::from_uuid(self.value)
    }
}

impl<T> Default for Id<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Id<T> {}
impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}
impl<T> Eq for Id<T> {}
impl<T> PartialOrd for Id<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<T> Ord for Id<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}
impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}
impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Id({})", self.value)
    }
}
impl<T> fmt::Display for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.value, f)
    }
}
impl<T> FromStr for Id<T> {
    type Err = KernelError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(s)
            .map(Self::from_uuid)
            .map_err(|_| KernelError::InvalidId(s.to_owned()))
    }
}
impl<T> From<Id<T>> for Uuid {
    fn from(id: Id<T>) -> Self {
        id.value
    }
}
impl<T> Serialize for Id<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.value)
    }
}
impl<'de, T> Deserialize<'de> for Id<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Company;
    struct Invoice;

    #[test]
    fn new_ids_are_uuid_v7_and_time_ordered() {
        let first: Id<Company> = Id::new();
        let second: Id<Company> = Id::new();
        assert_eq!(first.as_uuid().get_version_num(), 7);
        assert!(first <= second);
        assert_ne!(first, second);
    }

    #[test]
    fn ids_round_trip_through_strings_and_json() {
        let id: Id<Invoice> = Id::new();
        let parsed: Id<Invoice> = id.to_string().parse().unwrap();
        assert_eq!(parsed, id);
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, format!("\"{id}\""));
        assert_eq!(serde_json::from_str::<Id<Invoice>>(&json).unwrap(), id);
    }

    #[test]
    fn invalid_ids_are_rejected_with_a_code() {
        let error = "not-a-uuid".parse::<Id<Invoice>>().unwrap_err();
        assert_eq!(error.code().0, "kernel.invalid_id");
    }
}

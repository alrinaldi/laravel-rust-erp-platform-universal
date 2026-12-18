// SPDX-License-Identifier: AGPL-3.0-or-later
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::KernelError;

/// A tenant's short name: lower-case ASCII letter followed by 1–30 lower-case letters or digits.
/// It is used in host names (`<slug>.example.com`), connection names and database names, so the
/// alphabet is deliberately small (no dashes or underscores).
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TenantSlug(String);

impl TenantSlug {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Name of the runtime database connection for this tenant (ADR-008).
    #[must_use]
    pub fn connection_name(&self) -> String {
        format!("tenant_{}", self.0)
    }

    /// Conventional database name for this tenant (DATABASE_CONVENTIONS §1).
    #[must_use]
    pub fn database_name(&self) -> String {
        format!("erp_t_{}", self.0)
    }
}

impl FromStr for TenantSlug {
    type Err = KernelError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = s.as_bytes();
        let valid = (2..=31).contains(&bytes.len())
            && bytes.first().is_some_and(u8::is_ascii_lowercase)
            && bytes
                .iter()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
        if valid {
            Ok(Self(s.to_owned()))
        } else {
            Err(KernelError::InvalidTenantSlug(s.to_owned()))
        }
    }
}

impl fmt::Display for TenantSlug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for TenantSlug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TenantSlug({})", self.0)
    }
}

impl Serialize for TenantSlug {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for TenantSlug {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

/// The resolved tenant of the current request, job or command. Built only by the Tenancy context
/// after validating the slug against the landlord database — never from client input directly.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TenantContext {
    slug: TenantSlug,
}

impl TenantContext {
    #[must_use]
    pub fn new(slug: TenantSlug) -> Self {
        Self { slug }
    }

    #[must_use]
    pub fn slug(&self) -> &TenantSlug {
        &self.slug
    }

    #[must_use]
    pub fn connection_name(&self) -> String {
        self.slug.connection_name()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_slugs() {
        for good in ["ab", "acme", "myg", "plant2", "a234567890123456789012345678901"] {
            let slug: TenantSlug = good.parse().unwrap();
            assert_eq!(slug.connection_name(), format!("tenant_{good}"));
            assert_eq!(slug.database_name(), format!("erp_t_{good}"));
        }
    }

    #[test]
    fn invalid_slugs() {
        for bad in [
            "",
            "a",
            "1acme",
            "Acme",
            "ac-me",
            "ac_me",
            "acme.",
            "a2345678901234567890123456789012",
            "ácme",
        ] {
            assert_eq!(
                bad.parse::<TenantSlug>().unwrap_err().code().0,
                "kernel.invalid_tenant_slug",
                "{bad}"
            );
        }
    }
}

// SPDX-License-Identifier: AGPL-3.0-or-later
use std::fmt;
use std::str::FromStr;

use laravel::numeric::Decimal;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::KernelError;

/// A unit-of-measure code such as `PCS`, `KG`, `M2` (1–16 upper-case letters, digits or `_`).
/// Conversions between units belong to the Master Data context.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UomCode(String);

impl UomCode {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for UomCode {
    type Err = KernelError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let valid = (1..=16).contains(&s.len())
            && s.bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_');
        if valid {
            Ok(Self(s.to_owned()))
        } else {
            Err(KernelError::InvalidUom(s.to_owned()))
        }
    }
}

impl fmt::Display for UomCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for UomCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "UomCode({})", self.0)
    }
}

impl Serialize for UomCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for UomCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

/// An exact quantity in one unit of measure. Serializes the value as a string.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Quantity {
    value: Decimal,
    uom: UomCode,
}

impl Quantity {
    #[must_use]
    pub fn new(value: Decimal, uom: UomCode) -> Self {
        Self { value, uom }
    }

    pub fn parse(value: &str, uom: UomCode) -> Result<Self, KernelError> {
        let parsed = Decimal::from_str(value.trim()).map_err(|_| KernelError::InvalidDecimal(value.to_owned()))?;
        Ok(Self::new(parsed, uom))
    }

    #[must_use]
    pub fn value(&self) -> &Decimal {
        &self.value
    }

    #[must_use]
    pub fn uom(&self) -> &UomCode {
        &self.uom
    }

    pub fn checked_add(&self, other: &Self) -> Result<Self, KernelError> {
        self.same_uom(other)?;
        Ok(Self::new(&self.value + &other.value, self.uom.clone()))
    }

    pub fn checked_sub(&self, other: &Self) -> Result<Self, KernelError> {
        self.same_uom(other)?;
        Ok(Self::new(&self.value - &other.value, self.uom.clone()))
    }

    fn same_uom(&self, other: &Self) -> Result<(), KernelError> {
        if self.uom == other.uom {
            Ok(())
        } else {
            Err(KernelError::UomMismatch {
                left: self.uom.to_string(),
                right: other.uom.to_string(),
            })
        }
    }
}

impl<'de> Deserialize<'de> for Quantity {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Wire {
            value: String,
            uom: UomCode,
        }
        let wire = Wire::deserialize(deserializer)?;
        Self::parse(&wire.value, wire.uom).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pcs(text: &str) -> Quantity {
        Quantity::parse(text, "PCS".parse().unwrap()).unwrap()
    }

    #[test]
    fn same_unit_arithmetic_is_exact() {
        assert_eq!(
            pcs("0.000001").checked_add(&pcs("1.5")).unwrap().value().to_string(),
            "1.500001"
        );
        assert_eq!(pcs("10").checked_sub(&pcs("2.25")).unwrap().value().to_string(), "7.75");
    }

    #[test]
    fn different_units_do_not_mix() {
        let kg = Quantity::parse("1", "KG".parse().unwrap()).unwrap();
        assert_eq!(pcs("1").checked_add(&kg).unwrap_err().code().0, "kernel.uom_mismatch");
    }

    #[test]
    fn uom_codes_are_validated() {
        for good in ["PCS", "KG", "M2", "BOX_12"] {
            assert!(good.parse::<UomCode>().is_ok(), "{good}");
        }
        for bad in ["", "pcs", "KG-1", "TOO_LONG_UOM_CODE_X"] {
            assert!(bad.parse::<UomCode>().is_err(), "{bad}");
        }
    }

    #[test]
    fn json_uses_strings() {
        let json = serde_json::to_string(&pcs("2.5")).unwrap();
        assert_eq!(json, r#"{"value":"2.5","uom":"PCS"}"#);
        assert!(serde_json::from_str::<Quantity>(r#"{"value":2.5,"uom":"PCS"}"#).is_err());
    }
}

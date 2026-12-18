// SPDX-License-Identifier: AGPL-3.0-or-later
use std::cmp::Ordering;
use std::str::FromStr;

use laravel::numeric::Decimal;
use serde::{Deserialize, Deserializer, Serialize};

use crate::{CurrencyCode, KernelError, RoundingMode, round};

/// An exact amount of one currency. Arithmetic across currencies is an error, never an implicit
/// conversion. Serializes as `{"amount": "12.3400", "currency": "IDR"}` — the amount is a string.
///
/// Fields are private, so every `Money` goes through a constructor:
/// ```compile_fail
/// let money = erp_kernel::Money { amount: "1".parse().unwrap(), currency: erp_kernel::CurrencyCode::IDR };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Money {
    amount: Decimal,
    currency: CurrencyCode,
}

impl Money {
    #[must_use]
    pub fn new(amount: Decimal, currency: CurrencyCode) -> Self {
        Self { amount, currency }
    }

    /// Parse an amount written as text (`"1234.56"`). JSON numbers and floats are never accepted.
    pub fn parse(amount: &str, currency: CurrencyCode) -> Result<Self, KernelError> {
        let value = Decimal::from_str(amount.trim()).map_err(|_| KernelError::InvalidDecimal(amount.to_owned()))?;
        Ok(Self::new(value, currency))
    }

    #[must_use]
    pub fn zero(currency: CurrencyCode) -> Self {
        Self::new(Decimal::from(0), currency)
    }

    #[must_use]
    pub fn amount(&self) -> &Decimal {
        &self.amount
    }

    #[must_use]
    pub fn currency(&self) -> CurrencyCode {
        self.currency
    }

    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.amount.is_zero()
    }

    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.amount < Decimal::from(0)
    }

    pub fn checked_add(&self, other: &Self) -> Result<Self, KernelError> {
        self.same_currency(other)?;
        Ok(Self::new(&self.amount + &other.amount, self.currency))
    }

    pub fn checked_sub(&self, other: &Self) -> Result<Self, KernelError> {
        self.same_currency(other)?;
        Ok(Self::new(&self.amount - &other.amount, self.currency))
    }

    /// Multiply by an exact factor (quantity, rate, percentage as a fraction). Not rounded.
    #[must_use]
    pub fn times(&self, factor: &Decimal) -> Self {
        Self::new(&self.amount * factor, self.currency)
    }

    #[must_use]
    pub fn negated(&self) -> Self {
        Self::new(-self.amount.clone(), self.currency)
    }

    /// Round to `scale` fractional digits (the currency's minor units) with `mode`.
    pub fn rounded(&self, scale: i64, mode: RoundingMode) -> Result<Self, KernelError> {
        Ok(Self::new(round(&self.amount, scale, mode)?, self.currency))
    }

    /// Compare amounts of the same currency.
    pub fn compare(&self, other: &Self) -> Result<Ordering, KernelError> {
        self.same_currency(other)?;
        Ok(self.amount.cmp(&other.amount))
    }

    /// Sum amounts that must all be in `currency`.
    pub fn sum<'a>(currency: CurrencyCode, items: impl IntoIterator<Item = &'a Self>) -> Result<Self, KernelError> {
        items
            .into_iter()
            .try_fold(Self::zero(currency), |total, item| total.checked_add(item))
    }

    fn same_currency(&self, other: &Self) -> Result<(), KernelError> {
        if self.currency == other.currency {
            Ok(())
        } else {
            Err(KernelError::CurrencyMismatch {
                left: self.currency.to_string(),
                right: other.currency.to_string(),
            })
        }
    }
}

impl<'de> Deserialize<'de> for Money {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Wire {
            amount: String,
            currency: CurrencyCode,
        }
        let wire = Wire::deserialize(deserializer)?;
        Self::parse(&wire.amount, wire.currency).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idr(text: &str) -> Money {
        Money::parse(text, CurrencyCode::IDR).unwrap()
    }

    #[test]
    fn addition_is_exact() {
        let total = Money::sum(CurrencyCode::IDR, &[idr("0.1"), idr("0.2"), idr("1234567890.1234")]).unwrap();
        assert_eq!(total.amount().to_string(), "1234567890.4234");
    }

    #[test]
    fn mixing_currencies_is_an_error() {
        let usd = Money::parse("1", CurrencyCode::USD).unwrap();
        let error = idr("1").checked_add(&usd).unwrap_err();
        assert_eq!(error.code().0, "kernel.currency_mismatch");
        assert!(idr("1").compare(&usd).is_err());
    }

    #[test]
    fn line_amount_then_round_to_minor_units() {
        let price = idr("1999.995");
        let quantity: Decimal = "3".parse().unwrap();
        let line = price.times(&quantity).rounded(2, RoundingMode::HalfUp).unwrap();
        assert_eq!(line.amount().to_string(), "5999.99");
        assert_eq!(
            price
                .times(&quantity)
                .rounded(0, RoundingMode::HalfUp)
                .unwrap()
                .amount()
                .to_string(),
            "6000"
        );
    }

    #[test]
    fn json_uses_strings_and_rejects_numbers() {
        let json = serde_json::to_string(&idr("1234567890.1234")).unwrap();
        assert_eq!(json, r#"{"amount":"1234567890.1234","currency":"IDR"}"#);
        assert_eq!(serde_json::from_str::<Money>(&json).unwrap(), idr("1234567890.1234"));
        assert!(serde_json::from_str::<Money>(r#"{"amount":0.1,"currency":"IDR"}"#).is_err());
        assert!(serde_json::from_str::<Money>(r#"{"amount":"abc","currency":"IDR"}"#).is_err());
    }

    #[test]
    fn sign_helpers() {
        assert!(idr("-0.01").is_negative());
        assert!(idr("0.00").is_zero());
        assert_eq!(idr("5").negated(), idr("-5"));
    }
}

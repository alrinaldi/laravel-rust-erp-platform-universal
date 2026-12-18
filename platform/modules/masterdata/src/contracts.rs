// SPDX-License-Identifier: AGPL-3.0-or-later
pub use crate::items::{Item, Registration, item, register};
pub use crate::partners::{Address, Partner, PartnerData, PaymentTerms, partner, register_partner};
use erp_kernel::{Decimal, Quantity, UomCode};
use laravel::db;
use serde::Serialize;

#[derive(Serialize)]
pub struct Unit {
    pub code: UomCode,
    pub dimension: String,
    pub power10: i32,
}

pub async fn units() -> laravel::Result<Vec<Unit>> {
    db::query!("SELECT code,dimension,power10 FROM md_uoms ORDER BY dimension,power10")
        .select()
        .await?
        .iter()
        .map(|row| {
            Ok(Unit {
                code: row
                    .try_get::<String>("code")?
                    .parse()
                    .map_err(|_| laravel::abort(500))?,
                dimension: row.try_get("dimension")?,
                power10: row.try_get("power10")?,
            })
        })
        .collect()
}

/// Resolve both codes in the current tenant, even for identity conversions.
pub async fn convert(quantity: &Quantity, target: UomCode) -> laravel::Result<Quantity> {
    let source = quantity.uom().as_str();
    let destination = target.as_str();
    let shift = db::query!(
        "SELECT a.power10-b.power10 FROM md_uoms a
        JOIN md_uoms b ON a.dimension=b.dimension
        WHERE a.code={source} AND b.code={destination}"
    )
    .scalar::<i32>()
    .await?
    .ok_or_else(|| laravel::Error::msg("masterdata.incompatible_uom"))?;
    let value =
        scale(quantity.value(), shift).ok_or_else(|| laravel::Error::msg("masterdata.quantity_out_of_range"))?;
    Ok(Quantity::new(value, target))
}

// Both sides must fit numeric(18,6) exactly. No implicit rounding at the DB boundary.
fn fits(value: &Decimal) -> bool {
    value.abs() < Decimal::from(1_000_000_000_000_i64) && value.normalized().fractional_digit_count() <= 6
}
fn scale(value: &Decimal, shift: i32) -> Option<Decimal> {
    if !fits(value) {
        return None;
    }
    let factor = format!("1e{shift}").parse::<Decimal>().ok()?;
    let result = (value * &factor).normalized();
    fits(&result).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metric_scaling_is_exact_and_reversible() {
        for (input, shift, expected) in [
            ("0.000001", 3, "0.001"),
            ("-1.250000", 3, "-1250"),
            ("999999999999.999999", 0, "999999999999.999999"),
            ("0", -9, "0"),
        ] {
            let raw = input.parse().unwrap();
            let result = scale(&raw, shift).unwrap();
            assert_eq!(result, expected.parse::<Decimal>().unwrap());
            assert_eq!(scale(&result, -shift), Some(raw));
        }
    }
    #[test]
    fn rejects_precision_loss_and_overflow_on_either_side() {
        for (raw, shift) in [
            ("0.000001", -3),
            ("0.0000001", 3),
            ("1000000000000", -3),
            ("-1000000000", 3),
        ] {
            assert!(scale(&raw.parse().unwrap(), shift).is_none());
        }
    }
}

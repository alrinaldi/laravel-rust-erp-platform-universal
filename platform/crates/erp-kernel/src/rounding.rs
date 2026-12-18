// SPDX-License-Identifier: AGPL-3.0-or-later
use std::cmp::Ordering;

use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use crate::KernelError;

/// How to round a value to a given number of fractional digits.
/// The Currency context chooses the mode per currency (ADR-011); the default is `HalfUp`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundingMode {
    /// Halves away from zero: 2.5 → 3, -2.5 → -3.
    #[default]
    HalfUp,
    /// Halves toward zero: 2.5 → 2, -2.5 → -2.
    HalfDown,
    /// Halves to the even neighbour (banker's rounding): 2.5 → 2, 3.5 → 4.
    HalfEven,
    /// Away from zero whenever digits are dropped.
    Up,
    /// Toward zero (truncate).
    Down,
    /// Toward positive infinity.
    Ceiling,
    /// Toward negative infinity.
    Floor,
}

/// Largest supported scale; covers every numeric scale in DATABASE_CONVENTIONS §5.
pub const MAX_SCALE: i64 = 18;

/// Round `value` to `scale` fractional digits with `mode`. The result always has exactly `scale`
/// fractional digits (`12` at scale 2 is `12.00`). Exact decimal arithmetic only.
pub fn round(value: &Decimal, scale: i64, mode: RoundingMode) -> Result<Decimal, KernelError> {
    if !(0..=MAX_SCALE).contains(&scale) {
        return Err(KernelError::InvalidScale(scale));
    }
    let zero = Decimal::from(0);
    // `with_scale` drops extra digits without rounding, i.e. truncates toward zero.
    let truncated = value.with_scale(scale);
    let remainder = value - &truncated;
    if remainder.is_zero() {
        return Ok(truncated);
    }
    let unit = unit(scale)?;
    let away = if *value < zero {
        &truncated - &unit
    } else {
        &truncated + &unit
    };
    let half = &unit * &half_factor()?;
    let distance = remainder.abs().cmp(&half);
    let round_away = match mode {
        RoundingMode::Up => true,
        RoundingMode::Down => false,
        RoundingMode::Ceiling => *value > zero,
        RoundingMode::Floor => *value < zero,
        RoundingMode::HalfUp => distance != Ordering::Less,
        RoundingMode::HalfDown => distance == Ordering::Greater,
        RoundingMode::HalfEven => match distance {
            Ordering::Greater => true,
            Ordering::Less => false,
            Ordering::Equal => last_digit_is_odd(&truncated),
        },
    };
    Ok(if round_away { away.with_scale(scale) } else { truncated })
}

fn unit(scale: i64) -> Result<Decimal, KernelError> {
    let text = if scale == 0 {
        "1".to_owned()
    } else {
        format!(
            "0.{}1",
            "0".repeat(usize::try_from(scale - 1).map_err(|_| KernelError::InvalidScale(scale))?)
        )
    };
    text.parse().map_err(|_| KernelError::InvalidDecimal(text))
}

fn half_factor() -> Result<Decimal, KernelError> {
    "0.5".parse().map_err(|_| KernelError::InvalidDecimal("0.5".into()))
}

fn last_digit_is_odd(value: &Decimal) -> bool {
    value
        .to_string()
        .chars()
        .rev()
        .find(char::is_ascii_digit)
        .and_then(|digit| digit.to_digit(10))
        .is_some_and(|digit| digit % 2 == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(text: &str) -> Decimal {
        text.parse().unwrap()
    }

    fn r(value: &str, scale: i64, mode: RoundingMode) -> String {
        round(&d(value), scale, mode).unwrap().to_string()
    }

    #[test]
    fn half_modes_follow_the_tie_rules() {
        use RoundingMode::*;
        for (value, half_up, half_down, half_even) in [
            ("2.5", "3", "2", "2"),
            ("3.5", "4", "3", "4"),
            ("-2.5", "-3", "-2", "-2"),
            ("-3.5", "-4", "-3", "-4"),
            ("2.4", "2", "2", "2"),
            ("2.6", "3", "3", "3"),
        ] {
            assert_eq!(r(value, 0, HalfUp), half_up, "HalfUp {value}");
            assert_eq!(r(value, 0, HalfDown), half_down, "HalfDown {value}");
            assert_eq!(r(value, 0, HalfEven), half_even, "HalfEven {value}");
        }
    }

    #[test]
    fn directed_modes() {
        use RoundingMode::*;
        assert_eq!(r("1.231", 2, Up), "1.24");
        assert_eq!(r("-1.231", 2, Up), "-1.24");
        assert_eq!(r("1.239", 2, Down), "1.23");
        assert_eq!(r("-1.239", 2, Down), "-1.23");
        assert_eq!(r("1.231", 2, Ceiling), "1.24");
        assert_eq!(r("-1.239", 2, Ceiling), "-1.23");
        assert_eq!(r("1.239", 2, Floor), "1.23");
        assert_eq!(r("-1.231", 2, Floor), "-1.24");
    }

    #[test]
    fn exact_values_keep_their_value_and_get_the_scale() {
        assert_eq!(r("12", 2, RoundingMode::HalfUp), "12.00");
        assert_eq!(r("0.0001", 4, RoundingMode::HalfUp), "0.0001");
        assert_eq!(r("1234567890.12345", 4, RoundingMode::HalfEven), "1234567890.1234");
        assert_eq!(r("1234567890.12355", 4, RoundingMode::HalfEven), "1234567890.1236");
        assert_eq!(r("999.995", 2, RoundingMode::HalfUp), "1000.00");
    }

    #[test]
    fn idr_style_rounding_to_zero_decimals() {
        assert_eq!(r("10000.5", 0, RoundingMode::HalfUp), "10001");
        assert_eq!(r("10001.5", 0, RoundingMode::HalfEven), "10002");
    }

    #[test]
    fn scale_out_of_range_is_rejected() {
        assert_eq!(
            round(&d("1"), -1, RoundingMode::HalfUp).unwrap_err().code().0,
            "kernel.invalid_scale"
        );
        assert!(round(&d("1"), 19, RoundingMode::HalfUp).is_err());
    }
}

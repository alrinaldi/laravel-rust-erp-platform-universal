// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_audit::contracts::{Setting, setting};
use erp_kernel::{CurrencyCode, KernelError, Money, RoundingMode};
use laravel::db;
use serde::Serialize;

#[derive(Serialize)]
pub struct Currency {
    pub code: CurrencyCode,
    pub minor_units: i32,
    pub rounding_mode: RoundingMode,
    pub lock_version: i32,
}
impl Currency {
    pub fn round(&self, amount: &Money) -> Result<Money, KernelError> {
        if amount.currency() != self.code {
            return Err(KernelError::CurrencyMismatch {
                left: amount.currency().to_string(),
                right: self.code.to_string(),
            });
        }
        amount.rounded(i64::from(self.minor_units), self.rounding_mode)
    }
}

fn mode(text: &str) -> laravel::Result<RoundingMode> {
    serde_json::from_value(serde_json::Value::String(text.to_owned())).map_err(|_| laravel::abort(422))
}

pub async fn lookup(code: &str) -> laravel::Result<Currency> {
    find(code).await?.ok_or_else(|| laravel::abort(422))
}

pub async fn find(code: &str) -> laravel::Result<Option<Currency>> {
    let rows = db::query!("SELECT minor_units,rounding_mode,lock_version FROM cur_currencies WHERE code={code}")
        .select()
        .await?;
    let Some(row) = rows.first() else {
        return Ok(None);
    };
    Ok(Some(Currency {
        code: code.parse().map_err(|_| laravel::abort(422))?,
        minor_units: row.try_get("minor_units")?,
        rounding_mode: mode(&row.try_get::<String>("rounding_mode")?)?,
        lock_version: row.try_get("lock_version")?,
    }))
}

pub async fn codes() -> laravel::Result<Vec<String>> {
    db::query!("SELECT code FROM cur_currencies ORDER BY code")
        .select()
        .await?
        .iter()
        .map(|r| r.try_get("code"))
        .collect()
}

/// Currency policy applies across companies and is changed only from the operator CLI.
pub async fn set_rounding(code: &str, rounding: &str, version: i32) -> laravel::Result<()> {
    mode(rounding)?;
    db::transaction(async |tx| {
        let previous = db::query!(
            tx,
            "SELECT rounding_mode FROM cur_currencies WHERE code={code}
            AND lock_version={version} FOR UPDATE"
        )
        .scalar::<String>()
        .await?
        .ok_or_else(|| laravel::abort(409))?;
        if previous == rounding {
            return Ok(());
        }
        db::query!(
            tx,
            "UPDATE cur_currencies SET rounding_mode={rounding},lock_version=lock_version+1,updated_at=now()
            WHERE code={code} AND lock_version={version}"
        )
        .update()
        .await?;
        setting(
            tx,
            None,
            None,
            &format!("currency.{code}"),
            Setting::Rounding { mode: &previous },
            Setting::Rounding { mode: rounding },
        )
        .await
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policies_use_exact_decimal_ties_and_reject_other_currencies() {
        for (code, minor_units, rounding_mode, raw, expected) in [
            ("JPY", 0, RoundingMode::HalfUp, "-2.5", "-3"),
            ("IDR", 2, RoundingMode::HalfUp, "1000.005", "1000.01"),
            ("USD", 2, RoundingMode::HalfEven, "1000.005", "1000.00"),
            ("KWD", 3, RoundingMode::HalfUp, "-12.3455", "-12.346"),
            ("CLF", 4, RoundingMode::HalfUp, "1.00005", "1.0001"),
        ] {
            let code = code.parse().unwrap();
            let policy = Currency {
                code,
                minor_units,
                rounding_mode,
                lock_version: 0,
            };
            let result = policy.round(&Money::parse(raw, code).unwrap()).unwrap();
            assert_eq!(result.amount().to_string(), expected);
            assert!(policy.round(&Money::zero(CurrencyCode::EUR)).is_err());
        }
    }
}

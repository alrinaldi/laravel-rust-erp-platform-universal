// SPDX-License-Identifier: AGPL-3.0-or-later
use super::organization::scoped;
use erp_kernel::Quantity;
use erp_masterdata::contracts;
use laravel::console::{Console, command};

/// List the tenant's units and their metric scales.
#[command("masterdata:units")]
async fn units(slug: String, console: &mut Console) -> laravel::Result<()> {
    scoped(slug, async {
        console.line(serde_json::to_string(&contracts::units().await?)?);
        Ok(())
    })
    .await
}

/// Convert a quantity without rounding.
#[command("masterdata:convert")]
async fn convert(
    slug: String,
    value: String,
    source: String,
    target: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let quantity =
        Quantity::parse(&value, source.parse().map_err(|_| laravel::abort(422))?).map_err(|_| laravel::abort(422))?;
    let target = target.parse().map_err(|_| laravel::abort(422))?;
    scoped(slug, async {
        let result = contracts::convert(&quantity, target).await?;
        console.line(serde_json::to_string(&result)?);
        Ok(())
    })
    .await
}

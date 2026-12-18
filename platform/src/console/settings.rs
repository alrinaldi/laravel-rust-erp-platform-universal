// SPDX-License-Identifier: AGPL-3.0-or-later
use super::organization::scoped;
use erp_configuration::contracts as cfg;
use erp_currency::contracts as currency;
use laravel::console::{Console, command};

/// Show default values and the current version used for optimistic updates.
#[command("settings:show")]
async fn show(slug: String, console: &mut Console) -> laravel::Result<()> {
    scoped(slug, async {
        let d = cfg::tenant().await?;
        console.line(format!(
            "{} {} {} v{}",
            d.locale, d.timezone, d.currency, d.lock_version
        ));
        Ok(())
    })
    .await
}

/// Set the inherited UI language and initial timezone/currency of new companies.
#[command("settings:defaults")]
async fn defaults(
    slug: String,
    locale: String,
    timezone: String,
    currency: String,
    version: i32,
) -> laravel::Result<()> {
    scoped(
        slug,
        cfg::set_tenant(cfg::Defaults {
            locale,
            timezone,
            currency,
            lock_version: version,
        }),
    )
    .await
}

/// Inspect or change the tenant-wide rounding policy for a currency.
#[command("settings:currency")]
async fn rounding(
    slug: String,
    code: String,
    #[arg(long)] mode: Option<String>,
    #[arg(long)] version: Option<i32>,
    console: &mut Console,
) -> laravel::Result<()> {
    scoped(slug, async {
        match (mode, version) {
            (Some(mode), Some(version)) => currency::set_rounding(&code, &mode, version).await?,
            (None, None) => {}
            _ => return Err(laravel::abort(422)),
        }
        let policy = currency::lookup(&code).await?;
        console.line(serde_json::to_string(&policy)?);
        Ok(())
    })
    .await
}

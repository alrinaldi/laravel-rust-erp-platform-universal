// SPDX-License-Identifier: AGPL-3.0-or-later
use super::organization::scoped;
use erp_numbering::contracts::{Mode, Series, lookup};
use laravel::console::{Console, command};

/// Configure one monthly series. The optional site must belong to the company.
#[command("numbering:series")]
async fn series(
    slug: String,
    company: String,
    kind: String,
    period: String,
    mode: String,
    #[arg(long)] site: Option<String>,
) -> laravel::Result<()> {
    let mode = match mode.as_str() {
        "fast" => Mode::Fast,
        "gapless" => Mode::Gapless,
        _ => return Err(laravel::abort(422)),
    };
    scoped(slug, async {
        let series = Series::resolve(&company, site.as_deref(), &kind, &period).await?;
        crate::numbering::configure(&series, mode).await
    })
    .await
}

/// Reserve a fast number for a stable document UUID.
#[command("numbering:reserve")]
async fn reserve(
    slug: String,
    company: String,
    kind: String,
    period: String,
    document: String,
    #[arg(long)] site: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let id = document.parse().map_err(|_| laravel::abort(422))?;
    scoped(slug, async {
        let series = Series::resolve(&company, site.as_deref(), &kind, &period).await?;
        console.line(crate::numbering::reserve(&series, id).await?.number);
        Ok(())
    })
    .await
}

/// Find a committed assignment by company and document UUID.
#[command("numbering:lookup")]
async fn show(slug: String, company: String, document: String, console: &mut Console) -> laravel::Result<()> {
    let id = document.parse().map_err(|_| laravel::abort(422))?;
    scoped(slug, async {
        let company = erp_organization::contracts::company_id(&company).await?;
        let result = lookup(company, id).await?.ok_or_else(|| laravel::abort(404))?;
        console.line(serde_json::to_string(&result)?);
        Ok(())
    })
    .await
}

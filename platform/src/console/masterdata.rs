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

/// Create one company item. Retry with the same UUID and identical fields.
#[command("masterdata:create-item")]
async fn create_item(
    slug: String,
    company: String,
    code: String,
    name: String,
    unit: String,
    key: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let unit = unit.parse().map_err(|_| laravel::abort(422))?;
    let key = key.parse().map_err(|_| laravel::abort(422))?;
    scoped(slug, async {
        let company = erp_organization::contracts::company_id(&company).await?;
        let id = crate::items::create(company, &code, &name, unit, key).await?;
        console.line(id.to_string());
        Ok(())
    })
    .await
}

/// Inspect one item by company and code.
#[command("masterdata:item")]
async fn item(slug: String, company: String, code: String, console: &mut Console) -> laravel::Result<()> {
    scoped(slug, async {
        let company = erp_organization::contracts::company_id(&company).await?;
        console.line(serde_json::to_string(&contracts::item(company, &code).await?)?);
        Ok(())
    })
    .await
}

/// Register a customer, supplier or both from a local JSON file.
#[command("masterdata:create-partner")]
async fn create_partner(
    slug: String,
    company: String,
    path: String,
    key: String,
    console: &mut Console,
) -> laravel::Result<()> {
    use std::io::Read;
    let key = key.parse().map_err(|_| laravel::abort(422))?;
    const MAX_BYTES: u64 = 16384;
    let invalid = || laravel::Error::msg("masterdata.invalid_partner_file");
    let metadata = std::fs::metadata(&path).map_err(|_| invalid())?;
    if !metadata.is_file() || metadata.len() > MAX_BYTES {
        return Err(invalid());
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|file| file.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|_| invalid())?;
    if bytes.len() > MAX_BYTES as usize {
        return Err(invalid());
    }
    let data = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    scoped(slug, async {
        let company = erp_organization::contracts::company_id(&company).await?;
        let id = crate::partners::create(company, data, key).await?;
        console.line(id.to_string());
        Ok(())
    })
    .await
}

/// Display one company's partner record, including addresses.
#[command("masterdata:partner")]
async fn partner(slug: String, company: String, code: String, console: &mut Console) -> laravel::Result<()> {
    scoped(slug, async {
        let company = erp_organization::contracts::company_id(&company).await?;
        console.line(serde_json::to_string(&contracts::partner(company, &code).await?)?);
        Ok(())
    })
    .await
}

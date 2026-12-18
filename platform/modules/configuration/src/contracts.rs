// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_audit::contracts::{Setting, setting};
use erp_currency::contracts as currency;
use erp_localization::contracts as localization;
use erp_organization::contracts as org;
use laravel::db;
use uuid::Uuid;

pub struct Defaults {
    pub locale: String,
    pub timezone: String,
    pub currency: String,
    pub lock_version: i32,
}

pub async fn tenant() -> laravel::Result<Defaults> {
    let rows = db::query!("SELECT locale,timezone,currency,lock_version FROM cfg_tenant_defaults WHERE id=1")
        .select()
        .await?;
    let r = rows.first().ok_or_else(|| laravel::abort(503))?;
    Ok(Defaults {
        locale: r.try_get("locale")?,
        timezone: r.try_get("timezone")?,
        currency: r.try_get("currency")?,
        lock_version: r.try_get("lock_version")?,
    })
}

pub async fn set_tenant(next: Defaults) -> laravel::Result<()> {
    let Defaults {
        locale,
        timezone,
        currency,
        lock_version,
    } = next;
    db::transaction(async |tx| {
        db::query!(tx, "SELECT id FROM cfg_tenant_defaults WHERE id=1 FOR UPDATE")
            .select()
            .await?;
        let old = tenant().await?;
        if old.lock_version != lock_version {
            return Err(laravel::abort(409));
        }
        localization::validate(Some(&locale), &timezone).await?;
        currency::lookup(&currency).await?;
        if old.locale == locale && old.currency == currency && old.timezone == timezone {
            return Ok(());
        }
        db::query!(
            tx,
            "UPDATE cfg_tenant_defaults SET locale={locale},timezone={timezone},currency={currency},
            updated_at=now(),lock_version=lock_version+1 WHERE id=1 AND lock_version={lock_version}"
        )
        .update()
        .await?;
        setting(
            tx,
            None,
            None,
            "tenant.defaults",
            Setting::Defaults {
                locale: Some(&old.locale),
                timezone: &old.timezone,
                currency: &old.currency,
            },
            Setting::Defaults {
                locale: Some(&locale),
                timezone: &timezone,
                currency: &currency,
            },
        )
        .await
    })
    .await
}

/// The composition root locks the company and rechecks scope before invoking this command.
pub async fn set_company(
    tx: &mut db::Transaction<'_>,
    company: Uuid,
    actor: u64,
    next: Defaults,
) -> laravel::Result<()> {
    let old = org::companies(&[company])
        .await?
        .pop()
        .ok_or_else(|| laravel::abort(404))?;
    if old.lock_version != next.lock_version {
        return Err(laravel::abort(409));
    }
    let locale = (!next.locale.is_empty()).then_some(next.locale.as_str());
    localization::validate(locale, &next.timezone).await?;
    currency::lookup(&next.currency).await?;
    if old.locale.as_deref() == locale && old.timezone == next.timezone && old.currency == next.currency {
        return Ok(());
    }
    org::update_defaults(tx, company, next.lock_version, &next.timezone, &next.currency, locale).await?;
    setting(
        tx,
        Some(company),
        Some(actor),
        "company.defaults",
        Setting::Defaults {
            locale: old.locale.as_deref(),
            timezone: &old.timezone,
            currency: &old.currency,
        },
        Setting::Defaults {
            locale,
            timezone: &next.timezone,
            currency: &next.currency,
        },
    )
    .await
}

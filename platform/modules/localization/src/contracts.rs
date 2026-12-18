// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::db;

pub async fn validate(locale: Option<&str>, zone: &str) -> laravel::Result<()> {
    let supported = db::query!(
        "SELECT EXISTS (SELECT FROM pg_timezone_names WHERE name={zone})
        AND ({locale}::text IS NULL OR EXISTS (SELECT FROM l10n_locales WHERE code={locale}))"
    )
    .scalar::<bool>()
    .await?;
    if supported != Some(true) {
        return Err(laravel::abort(422));
    }
    Ok(())
}

pub async fn zones() -> laravel::Result<Vec<String>> {
    db::query!("SELECT name FROM pg_timezone_names WHERE name='UTC' OR (name LIKE '%/%' AND name NOT LIKE 'posix/%' AND name NOT LIKE 'right/%') ORDER BY name")
        .select().await?.iter().map(|row|row.try_get("name")).collect()
}

/// Resolve an instant to a business date without using the connection or browser timezone.
pub async fn business_date(zone: &str, epoch_seconds: i64) -> laravel::Result<String> {
    db::query!(
        "SELECT to_char(to_timestamp({epoch_seconds}::bigint) AT TIME ZONE name,'YYYY-MM-DD')
        FROM pg_timezone_names WHERE name={zone}"
    )
    .scalar::<String>()
    .await?
    .ok_or_else(|| laravel::abort(422))
}

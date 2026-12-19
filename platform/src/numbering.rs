// SPDX-License-Identifier: AGPL-3.0-or-later
//! Tenant-scoped application boundary. Call after authorizing the document and its scope.
use erp_audit::contracts::{Event, write};
use erp_integration::contracts::append;
use erp_numbering::contracts::{Allocation, Assignment, Mode, NumberAllocator, Series};
use erp_platform_audit::contracts::correlation;
use laravel::db;
use uuid::Uuid;

pub(crate) async fn configure(series: &Series, mode: Mode) -> laravel::Result<()> {
    db::transaction(async |tx| {
        if let Some(id) = series.configure(tx, mode).await? {
            let company = series.company();
            let prefix = series.prefix();
            let mode = mode.code();
            write(tx, company, Event::Series { id, prefix, mode }).await?;
            append(
                tx,
                company,
                correlation(),
                "num.series.created",
                1,
                serde_json::json!({"series_id":id,"prefix":prefix,"mode":mode}),
            )
            .await?;
        }
        Ok(())
    })
    .await
}

/// Reserve before the business transaction. A later posting failure leaves the reservation in place.
pub async fn reserve(series: &Series, document: Uuid) -> laravel::Result<Assignment> {
    if db::in_transaction()? {
        return Err(laravel::Error::msg("numbering.fast_requires_own_transaction"));
    }
    db::transaction(async |tx| assign(tx, series, document, Mode::Fast).await).await
}

/// Allocate inside the posting transaction. Propagate any error to roll back the whole posting.
pub async fn gapless(tx: &mut db::Transaction<'_>, series: &Series, document: Uuid) -> laravel::Result<Assignment> {
    assign(tx, series, document, Mode::Gapless).await
}

async fn assign(
    tx: &mut db::Transaction<'_>,
    series: &Series,
    document: Uuid,
    mode: Mode,
) -> laravel::Result<Assignment> {
    let assignment = match NumberAllocator::allocate(tx, series, document, mode).await? {
        Allocation::Replay(previous) => return Ok(previous),
        Allocation::New(assignment) => assignment,
    };
    let company = series.company();
    let mode = mode.code();
    write(
        tx,
        company,
        Event::Number {
            series: assignment.series_id,
            document,
            number: &assignment.number,
            mode,
        },
    )
    .await?;
    append(
        tx,
        company,
        correlation(),
        "num.number.assigned",
        1,
        serde_json::json!({
            "series_id":assignment.series_id,"document_id":document,"number":assignment.number,"mode":mode
        }),
    )
    .await?;
    Ok(assignment)
}

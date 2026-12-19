// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_organization::contracts as org;
use laravel::db;
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Fast,
    Gapless,
}

impl Mode {
    pub fn code(self) -> &'static str {
        match self {
            Self::Fast => "fast",
            Self::Gapless => "gapless",
        }
    }
}

fn month(input: &str) -> Option<i32> {
    let (year, month) = input.split_once('-')?;
    if year.len() != 4 || month.len() != 2 || !year.bytes().chain(month.bytes()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let year = year.parse::<i32>().ok()?;
    let month = month.parse::<i32>().ok()?;
    (year > 0 && (1..=12).contains(&month)).then_some(year * 100 + month)
}

fn active_tenant() -> laravel::Result<Uuid> {
    laravel::context::get::<Uuid>("tenant_id").ok_or_else(|| laravel::abort(403))
}

/// Resolve codes in the active tenant. Callers authorize the company and site before use.
pub struct Series {
    tenant: Uuid,
    company: Uuid,
    site: Option<Uuid>,
    kind: String,
    period: i32,
    prefix: String,
}

impl Series {
    pub async fn resolve(company: &str, site: Option<&str>, kind: &str, period: &str) -> laravel::Result<Self> {
        if !(1..=32).contains(&kind.len())
            || !kind
                .bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, b'_' | b'-'))
        {
            return Err(laravel::abort(422));
        }
        let tenant = active_tenant()?;
        let period = month(period).ok_or_else(|| laravel::abort(422))?;
        let id = org::company_id(company).await?;
        let (site, prefix) = match site {
            Some(code) => (
                Some(org::site_id(id, code).await?),
                format!("{kind}/{company}/{code}/{period:06}"),
            ),
            None => (None, format!("{kind}/{company}/{period:06}")),
        };
        Ok(Self {
            tenant,
            company: id,
            site,
            kind: kind.to_owned(),
            period,
            prefix,
        })
    }
    fn check_tenant(&self) -> laravel::Result<()> {
        if active_tenant()? != self.tenant {
            return Err(laravel::abort(403));
        }
        Ok(())
    }

    pub fn company(&self) -> Uuid {
        self.company
    }
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Return an ID only for a newly configured series. A mode change is a conflict.
    pub async fn configure(&self, tx: &mut db::Transaction<'_>, mode: Mode) -> laravel::Result<Option<Uuid>> {
        self.check_tenant()?;
        let (company, site, kind, period, prefix, mode) = (
            self.company,
            self.site,
            self.kind.as_str(),
            self.period,
            self.prefix.as_str(),
            mode.code(),
        );
        let id = db::query!(
            tx,
            "INSERT INTO num_series(company_id,site_id,document_type,period,prefix,mode)
            VALUES({company},{site},{kind},{period},{prefix},{mode})
            ON CONFLICT ON CONSTRAINT uq_num_series__scope DO NOTHING RETURNING id"
        )
        .scalar::<Uuid>()
        .await?;
        if id.is_none() {
            let same = db::query!(
                tx,
                "SELECT id FROM num_series WHERE company_id={company} AND site_id IS NOT DISTINCT FROM {site}
                AND document_type={kind} AND period={period} AND mode={mode}"
            )
            .scalar::<Uuid>()
            .await?;
            if same.is_none() {
                return Err(laravel::abort(409));
            }
        }
        Ok(id)
    }
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct Assignment {
    pub series_id: Uuid,
    pub document_id: Uuid,
    pub number: String,
}

pub async fn lookup(company: Uuid, document: Uuid) -> laravel::Result<Option<Assignment>> {
    active_tenant()?;
    let rows = db::query!(
        "SELECT series_id,number FROM num_assignments WHERE company_id={company} AND document_id={document}"
    )
    .select()
    .await?;
    rows.first()
        .map(|r| {
            Ok(Assignment {
                series_id: r.try_get("series_id")?,
                document_id: document,
                number: r.try_get("number")?,
            })
        })
        .transpose()
}

#[must_use]
pub enum Allocation {
    New(Assignment),
    Replay(Assignment),
}

pub struct NumberAllocator;
impl NumberAllocator {
    /// The calling use case appends audit and outbox records for New in this transaction.
    pub async fn allocate(
        tx: &mut db::Transaction<'_>,
        series: &Series,
        document: Uuid,
        mode: Mode,
    ) -> laravel::Result<Allocation> {
        series.check_tenant()?;
        if document.is_nil() {
            return Err(laravel::abort(422));
        }
        let (company, site, kind, period) = (series.company, series.site, series.kind.as_str(), series.period);
        let rows = db::query!(
            tx,
            "SELECT id,mode,prefix,last_value FROM num_series WHERE company_id={company}
            AND site_id IS NOT DISTINCT FROM {site} AND document_type={kind} AND period={period} FOR UPDATE"
        )
        .select()
        .await?;
        let row = rows.first().ok_or_else(|| laravel::abort(404))?;
        let id = row.try_get::<Uuid>("id")?;
        if row.try_get::<String>("mode")? != mode.code() {
            return Err(laravel::abort(409));
        }
        // A retry waits for the previous transaction before it checks for a committed result.
        if let Some(previous) = lookup(company, document).await? {
            if previous.series_id != id {
                return Err(laravel::abort(409));
            }
            return Ok(Allocation::Replay(previous));
        }
        let prefix = row.try_get::<String>("prefix")?;
        let ordinal = row
            .try_get::<i64>("last_value")?
            .checked_add(1)
            .ok_or_else(|| laravel::abort(409))?;
        let number = format!("{prefix}/{ordinal:06}");
        // A simultaneous request for this document in another series must not advance this counter.
        db::query!(
            tx,
            "INSERT INTO num_assignments(company_id,series_id,document_id,ordinal,number)
            VALUES({company},{id},{document},{ordinal},{number})
            ON CONFLICT ON CONSTRAINT uq_num_assignments__document DO NOTHING RETURNING id"
        )
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(409))?;
        db::query!(
            tx,
            "UPDATE num_series SET last_value={ordinal},lock_version=lock_version+1,updated_at=now()
            WHERE company_id={company} AND id={id}"
        )
        .update()
        .await?;
        Ok(Allocation::New(Assignment {
            series_id: id,
            document_id: document,
            number,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_only_canonical_calendar_months() {
        assert_eq!(month("2026-12"), Some(202612));
        assert_eq!(month("2027-01"), Some(202701));
        for invalid in [
            "2026-00",
            "2026-13",
            "2026-1",
            "0000-01",
            "2026-+1",
            "+026-05",
            "202612",
            "2026-01-01",
        ] {
            assert_eq!(month(invalid), None);
        }
    }
}

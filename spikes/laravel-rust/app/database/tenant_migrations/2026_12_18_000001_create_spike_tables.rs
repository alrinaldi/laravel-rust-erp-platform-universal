// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    laravel::db::query!(tx, "CREATE TABLE spike_probes (
        id uuid PRIMARY KEY,
        label text NOT NULL,
        expected_tenant text NOT NULL,
        seen_tenant text NOT NULL,
        connection_name text NOT NULL,
        created_at timestamptz NOT NULL DEFAULT now())").statement().await?;
    laravel::db::query!(tx, "CREATE TABLE spike_invoices (
        id uuid PRIMARY KEY,
        number text NOT NULL UNIQUE,
        amount numeric(19,4) NOT NULL,
        currency_code char(3) NOT NULL,
        created_at timestamptz NOT NULL DEFAULT now())").statement().await?;
    Ok(())
}

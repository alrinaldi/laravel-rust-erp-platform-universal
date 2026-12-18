// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "CREATE TABLE identity_factors (
        user_id bigint PRIMARY KEY REFERENCES users(id),
        id uuid NOT NULL UNIQUE,
        encrypted_secret text NOT NULL,
        last_step bigint NOT NULL CHECK (last_step >= 0),
        created_at timestamptz NOT NULL DEFAULT now(),
        lock_version integer NOT NULL DEFAULT 0
    )").statement().await?;
    db::query!(tx, "CREATE TABLE identity_recovery_codes (
        factor_id uuid NOT NULL REFERENCES identity_factors(id) ON DELETE CASCADE,
        digest char(64) NOT NULL,
        PRIMARY KEY (factor_id, digest)
    )").statement().await?;
    db::query!(tx, "CREATE TABLE identity_mfa_required_tenants (
        tenant_id uuid PRIMARY KEY REFERENCES tenancy_tenants(id),
        created_at timestamptz NOT NULL DEFAULT now()
    )").statement().await?;
    Ok(())
}

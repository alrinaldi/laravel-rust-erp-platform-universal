// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "ALTER TABLE users ADD COLUMN is_platform_operator boolean NOT NULL DEFAULT false").statement().await?;
    db::query!(tx, "CREATE TABLE identity_memberships (
        user_id bigint NOT NULL REFERENCES users(id),
        tenant_id uuid NOT NULL REFERENCES tenancy_tenants(id),
        is_admin boolean NOT NULL DEFAULT false,
        revoked_at timestamptz,
        created_at timestamptz NOT NULL DEFAULT now(),
        updated_at timestamptz NOT NULL DEFAULT now(),
        lock_version integer NOT NULL DEFAULT 0,
        PRIMARY KEY (user_id, tenant_id)
    )").statement().await?;
    db::query!(tx, "CREATE INDEX ix_identity_memberships__tenant_id ON identity_memberships (tenant_id)").statement().await?;
    Ok(())
}

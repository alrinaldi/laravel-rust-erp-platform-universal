// SPDX-License-Identifier: AGPL-3.0-or-later
// Ownership: landlord (platform) tables of the Tenancy context (ADR-008, DATABASE_CONVENTIONS).
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    laravel::db::query!(
        tx,
        "CREATE TABLE tenancy_tenants (
            id uuid PRIMARY KEY,
            slug text NOT NULL,
            name text NOT NULL,
            status text NOT NULL,
            database_name text NOT NULL,
            created_at timestamptz NOT NULL DEFAULT now(),
            updated_at timestamptz NOT NULL DEFAULT now(),
            lock_version integer NOT NULL DEFAULT 0,
            CONSTRAINT uq_tenancy_tenants__slug UNIQUE (slug),
            CONSTRAINT uq_tenancy_tenants__database_name UNIQUE (database_name),
            CONSTRAINT ck_tenancy_tenants__slug CHECK (slug ~ '^[a-z][a-z0-9]{{1,30}}$'),
            CONSTRAINT ck_tenancy_tenants__name CHECK (char_length(name) BETWEEN 1 AND 200),
            CONSTRAINT ck_tenancy_tenants__status CHECK (status IN ('provisioning', 'active', 'suspended'))
        )"
    )
    .statement()
    .await?;
    laravel::db::query!(
        tx,
        "CREATE TABLE tenancy_domains (
            id uuid PRIMARY KEY,
            tenant_id uuid NOT NULL,
            host text NOT NULL,
            created_at timestamptz NOT NULL DEFAULT now(),
            CONSTRAINT fk_tenancy_domains__tenant_id FOREIGN KEY (tenant_id) REFERENCES tenancy_tenants (id) ON DELETE CASCADE,
            CONSTRAINT uq_tenancy_domains__host UNIQUE (host),
            CONSTRAINT ck_tenancy_domains__host CHECK (host = lower(host) AND char_length(host) BETWEEN 1 AND 253)
        )"
    )
    .statement()
    .await?;
    laravel::db::query!(tx, "CREATE INDEX ix_tenancy_domains__tenant_id ON tenancy_domains (tenant_id)")
        .statement()
        .await?;
    Ok(())
}

// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::db::{Transaction, query};
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(
        tx,
        "CREATE TABLE ntf_preferences (
            company_id uuid NOT NULL REFERENCES org_companies(id),
            user_id bigint NOT NULL CHECK(user_id>0),
            enabled boolean NOT NULL DEFAULT true,
            locale text REFERENCES l10n_locales(code),
            lock_version integer NOT NULL DEFAULT 0 CHECK(lock_version>=0),
            created_at timestamptz NOT NULL DEFAULT now(),
            updated_at timestamptz NOT NULL DEFAULT now(),
            PRIMARY KEY(company_id,user_id)
        )"
    )
    .statement()
    .await?;
    query!(
        tx,
        "CREATE TABLE ntf_deliveries (
            id uuid PRIMARY KEY DEFAULT uuidv7(),
            company_id uuid NOT NULL REFERENCES org_companies(id),
            user_id bigint NOT NULL CHECK(user_id>0),
            event_id uuid NOT NULL,
            resource_id uuid NOT NULL,
            template text NOT NULL CHECK(template IN ('document.uploaded','document.held','document.released')),
            template_version integer NOT NULL CHECK(template_version=1),
            locale text NOT NULL REFERENCES l10n_locales(code),
            status text NOT NULL CHECK(status IN ('delivered','suppressed')),
            created_at timestamptz NOT NULL DEFAULT now(),
            read_at timestamptz CHECK(read_at IS NULL OR status='delivered'),
            UNIQUE(company_id,user_id,event_id)
        )"
    )
    .statement()
    .await?;
    query!(
        tx,
        "CREATE INDEX ix_ntf_inbox ON ntf_deliveries(company_id,user_id,id DESC) WHERE status='delivered'"
    )
    .statement()
    .await?;
    query!(
        tx,
        "DO $$ BEGIN IF EXISTS (SELECT FROM pg_roles WHERE rolname='erp_app') THEN
            REVOKE ALL ON ntf_preferences,ntf_deliveries FROM erp_app;
            GRANT SELECT,INSERT ON ntf_preferences,ntf_deliveries TO erp_app;
            GRANT UPDATE(enabled,locale,lock_version,updated_at) ON ntf_preferences TO erp_app;
            GRANT UPDATE(read_at) ON ntf_deliveries TO erp_app;
            END IF; END $$"
    )
    .statement()
    .await?;
    Ok(())
}

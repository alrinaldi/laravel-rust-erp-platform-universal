// SPDX-License-Identifier: AGPL-3.0-or-later
// Company-owned. Delivery state belongs in a separate table from immutable event bodies.
use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(
        tx,
        "CREATE TABLE int_outbox_events(
        id uuid CONSTRAINT pk_int_outbox_events PRIMARY KEY DEFAULT uuidv7(),
        tenant_id uuid NOT NULL,
        company_id uuid NOT NULL CONSTRAINT fk_int_outbox_events__company REFERENCES org_companies(id),
        correlation_id uuid NOT NULL,
        occurred_at timestamptz NOT NULL DEFAULT clock_timestamp(),
        event_type varchar(80) NOT NULL,
        schema_version integer NOT NULL CONSTRAINT ck_int_outbox_events__version CHECK(schema_version>0),
        payload jsonb NOT NULL CONSTRAINT ck_int_outbox_events__payload CHECK(
            jsonb_typeof(payload)='object' AND octet_length(payload::text)<=16384),
        CONSTRAINT uq_int_outbox_events__company_id UNIQUE(company_id,id)
    )"
    )
    .statement()
    .await?;
    query!(
        tx,
        "CREATE FUNCTION int_outbox_immutable() RETURNS trigger LANGUAGE plpgsql AS $fn$
        BEGIN RAISE EXCEPTION 'integration.append_only' USING ERRCODE='42501'; END $fn$"
    )
    .statement()
    .await?;
    query!(
        tx,
        "CREATE TRIGGER int_outbox_immutable BEFORE UPDATE OR DELETE OR TRUNCATE ON int_outbox_events
        FOR EACH STATEMENT EXECUTE FUNCTION int_outbox_immutable()"
    )
    .statement()
    .await?;
    query!(
        tx,
        "DO $$ BEGIN IF EXISTS (SELECT FROM pg_roles WHERE rolname='erp_app') THEN
        REVOKE ALL ON int_outbox_events FROM erp_app;
        GRANT SELECT,INSERT ON int_outbox_events TO erp_app;
        END IF; END $$"
    )
    .statement()
    .await?;
    Ok(())
}

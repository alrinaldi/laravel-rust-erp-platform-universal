// SPDX-License-Identifier: AGPL-3.0-or-later
// Company-owned monthly series and permanent assignments. NULL site means company-wide.
use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(tx,"CREATE TABLE num_series (
        id uuid CONSTRAINT pk_num_series PRIMARY KEY DEFAULT uuidv7(),
        company_id uuid NOT NULL CONSTRAINT fk_num_series__company REFERENCES org_companies(id),
        site_id uuid,
        document_type varchar(32) NOT NULL CONSTRAINT ck_num_series__type CHECK(document_type<>'' AND document_type !~ '[^A-Z0-9_-]'),
        period integer NOT NULL CONSTRAINT ck_num_series__period CHECK(period BETWEEN 101 AND 999912 AND period%100 BETWEEN 1 AND 12),
        mode text NOT NULL CONSTRAINT ck_num_series__mode CHECK(mode IN ('fast','gapless')),
        prefix varchar(110) NOT NULL,
        last_value bigint NOT NULL DEFAULT 0 CONSTRAINT ck_num_series__counter CHECK(last_value>=0),
        lock_version bigint NOT NULL DEFAULT 0,
        created_at timestamptz NOT NULL DEFAULT now(),updated_at timestamptz NOT NULL DEFAULT now(),
        CONSTRAINT fk_num_series__site FOREIGN KEY(company_id,site_id) REFERENCES org_units(company_id,id),
        CONSTRAINT uq_num_series__company_id UNIQUE(company_id,id),
        CONSTRAINT uq_num_series__scope UNIQUE NULLS NOT DISTINCT(company_id,site_id,document_type,period)
    )").statement().await?;
    query!(
        tx,
        "CREATE TABLE num_assignments (
        id uuid CONSTRAINT pk_num_assignments PRIMARY KEY DEFAULT uuidv7(),
        company_id uuid NOT NULL,
        series_id uuid NOT NULL,
        document_id uuid NOT NULL,
        ordinal bigint NOT NULL CONSTRAINT ck_num_assignments__ordinal CHECK(ordinal>0),
        number varchar(130) NOT NULL,
        created_at timestamptz NOT NULL DEFAULT now(),
        CONSTRAINT fk_num_assignments__series FOREIGN KEY(company_id,series_id) REFERENCES num_series(company_id,id),
        CONSTRAINT uq_num_assignments__company_id UNIQUE(company_id,id),
        CONSTRAINT uq_num_assignments__document UNIQUE(company_id,document_id),
        CONSTRAINT uq_num_assignments__ordinal UNIQUE(series_id,ordinal),
        CONSTRAINT uq_num_assignments__number UNIQUE(company_id,number)
    )"
    )
    .statement()
    .await?;
    query!(
        tx,
        "CREATE FUNCTION num_immutable() RETURNS trigger LANGUAGE plpgsql AS $fn$
        BEGIN RAISE EXCEPTION 'numbering.immutable' USING ERRCODE='42501'; END $fn$"
    )
    .statement()
    .await?;
    query!(
        tx,
        "CREATE TRIGGER num_assignments_immutable BEFORE UPDATE OR DELETE OR TRUNCATE ON num_assignments
        FOR EACH STATEMENT EXECUTE FUNCTION num_immutable()"
    )
    .statement()
    .await?;
    query!(tx,"CREATE TRIGGER num_series_immutable BEFORE UPDATE OF id,company_id,site_id,document_type,period,mode,prefix OR DELETE OR TRUNCATE ON num_series
        FOR EACH STATEMENT EXECUTE FUNCTION num_immutable()").statement().await?;
    query!(
        tx,
        "DO $$ BEGIN IF EXISTS (SELECT FROM pg_roles WHERE rolname='erp_app') THEN
        REVOKE ALL ON num_series,num_assignments FROM erp_app;
        GRANT SELECT,INSERT ON num_series,num_assignments TO erp_app;
        GRANT UPDATE(last_value,lock_version,updated_at) ON num_series TO erp_app;
        END IF; END $$"
    )
    .statement()
    .await?;
    Ok(())
}

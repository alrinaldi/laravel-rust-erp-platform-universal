// SPDX-License-Identifier: AGPL-3.0-or-later
// Company-owned attachment metadata. The private object is stored separately.
use laravel::db::{Transaction, query};
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(tx,"CREATE TABLE doc_attachments(
        id uuid CONSTRAINT pk_doc_attachments PRIMARY KEY DEFAULT uuidv7(),
        company_id uuid NOT NULL CONSTRAINT fk_doc_attachments__company REFERENCES org_companies(id),
        uploaded_by bigint NOT NULL,
        creation_key uuid NOT NULL,
        filename varchar(160) NOT NULL,
        media_type text NOT NULL CONSTRAINT ck_doc_attachments__type CHECK(media_type IN ('application/pdf','image/png','image/jpeg')),
        byte_size integer NOT NULL CONSTRAINT ck_doc_attachments__size CHECK(byte_size BETWEEN 1 AND 5242880),
        sha256 text NOT NULL CONSTRAINT ck_doc_attachments__hash CHECK(length(sha256)=64 AND sha256 !~ '[^a-f0-9]'),
        storage_key text NOT NULL CONSTRAINT uq_doc_attachments__storage UNIQUE,
        legal_hold boolean NOT NULL DEFAULT false,
        retain_until timestamptz,
        lock_version integer NOT NULL DEFAULT 0,
        created_at timestamptz NOT NULL DEFAULT now(),updated_at timestamptz NOT NULL DEFAULT now(),
        CONSTRAINT uq_doc_attachments__company_id UNIQUE(company_id,id),
        CONSTRAINT uq_doc_attachments__creation UNIQUE(company_id,uploaded_by,creation_key)
    )").statement().await?;
    query!(
        tx,
        "CREATE FUNCTION doc_protect_retention() RETURNS trigger LANGUAGE plpgsql AS $fn$
        BEGIN IF OLD.legal_hold OR OLD.retain_until>now() THEN
            RAISE EXCEPTION 'documents.retained' USING ERRCODE='42501';
        END IF; RETURN OLD; END $fn$"
    )
    .statement()
    .await?;
    query!(
        tx,
        "CREATE TRIGGER doc_protect_retention BEFORE DELETE ON doc_attachments
        FOR EACH ROW EXECUTE FUNCTION doc_protect_retention()"
    )
    .statement()
    .await?;
    Ok(())
}

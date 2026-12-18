// SPDX-License-Identifier: AGPL-3.0-or-later
// Tenant-shared reference data. One unit represents 10^power10 base units.
use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(
        tx,
        "CREATE TABLE md_uoms (
        id uuid CONSTRAINT pk_md_uoms PRIMARY KEY DEFAULT uuidv7(),
        code text NOT NULL CONSTRAINT uq_md_uoms__code UNIQUE,
        dimension text NOT NULL,
        power10 integer NOT NULL,
        created_at timestamptz NOT NULL DEFAULT now(),
        updated_at timestamptz NOT NULL DEFAULT now(),
        CONSTRAINT ck_md_uoms__code CHECK (length(code) BETWEEN 1 AND 16 AND code !~ '[^A-Z0-9_]'),
        CONSTRAINT ck_md_uoms__dimension CHECK (dimension IN ('count','mass','length','volume')),
        CONSTRAINT ck_md_uoms__power CHECK (power10 BETWEEN -6 AND 6),
        CONSTRAINT uq_md_uoms__scale UNIQUE (dimension,power10)
    )"
    )
    .statement()
    .await?;
    query!(
        tx,
        "INSERT INTO md_uoms (code,dimension,power10) VALUES
        ('PCS','count',0),
        ('MG','mass',-6),('G','mass',-3),('KG','mass',0),('T','mass',3),
        ('MM','length',-3),('CM','length',-2),('M','length',0),('KM','length',3),
        ('ML','volume',-3),('L','volume',0)"
    )
    .statement()
    .await?;
    Ok(())
}

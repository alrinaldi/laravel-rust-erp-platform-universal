// SPDX-License-Identifier: AGPL-3.0-or-later
// Identity owns these landlord tables. Both are new and empty when their indexes are built.
use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "SET LOCAL lock_timeout='5s'").statement().await?;
    db::query!(tx, "SET LOCAL statement_timeout='30s'").statement().await?;
    db::query!(
        tx,
        "CREATE TABLE identity_password_resets (
            user_id bigint PRIMARY KEY,
            digest char(64) NOT NULL,
            expires_at timestamptz NOT NULL,
            CONSTRAINT uq_identity_password_resets__digest UNIQUE (digest),
            CONSTRAINT fk_identity_password_resets__user_id FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
        )"
    )
    .statement()
    .await?;
    db::query!(
        tx,
        "CREATE TABLE identity_workspace_sessions (
            id uuid PRIMARY KEY,
            source_hash char(64) NOT NULL,
            user_id bigint NOT NULL,
            tenant_id uuid NOT NULL,
            host text NOT NULL,
            ticket_hash char(64),
            ticket_expires_at timestamptz NOT NULL,
            credential_hash char(64) NOT NULL,
            factor_id uuid,
            signed_in_at bigint NOT NULL,
            expires_at timestamptz NOT NULL,
            CONSTRAINT uq_identity_workspace_sessions__source UNIQUE (source_hash),
            CONSTRAINT uq_identity_workspace_sessions__ticket UNIQUE (ticket_hash),
            CONSTRAINT fk_identity_workspace_sessions__membership FOREIGN KEY (user_id,tenant_id)
                REFERENCES identity_memberships(user_id,tenant_id) ON DELETE CASCADE,
            CONSTRAINT fk_identity_workspace_sessions__factor FOREIGN KEY (factor_id)
                REFERENCES identity_factors(id) ON DELETE CASCADE
        )"
    )
    .statement()
    .await?;
    db::query!(
        tx,
        "CREATE INDEX ix_identity_workspace_sessions__membership ON identity_workspace_sessions(user_id,tenant_id)"
    )
    .statement()
    .await?;
    db::query!(
        tx,
        "CREATE INDEX ix_identity_workspace_sessions__factor ON identity_workspace_sessions(factor_id)"
    )
    .statement()
    .await?;
    db::query!(
        tx,
        "CREATE INDEX ix_identity_workspace_sessions__expiry ON identity_workspace_sessions(expires_at)"
    )
    .statement()
    .await?;
    Ok(())
}

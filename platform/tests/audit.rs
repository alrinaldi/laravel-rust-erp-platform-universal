// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::{db, testing::prelude::*};
use uuid::Uuid;

#[test]
fn catalogue_v1_is_unique_and_covers_security_events() {
    let landlord = erp_platform_audit::contracts::CATALOGUE;
    let tenant = erp_audit::contracts::CATALOGUE;
    for stream in [landlord, tenant] {
        assert_eq!(
            stream.len(),
            stream.iter().collect::<std::collections::HashSet<_>>().len()
        );
    }
    for name in [
        "auth.signin.succeeded",
        "auth.signin.failed",
        "auth.mfa.enrolled",
        "auth.password.reset",
        "membership.revoked",
        "tenant.provisioned",
    ] {
        assert!(landlord.contains(&name));
    }
    for name in [
        "iam.role.assigned",
        "iam.role.unassigned",
        "org.company.created",
        "cfg.setting.changed",
        "md.partner.created",
        "ntf.preference.changed",
        "doc.attachment.created",
        "doc.attachment.downloaded",
        "doc.attachment.hold_changed",
        "num.series.created",
        "num.number.assigned",
        "security.access_denied",
    ] {
        assert!(tenant.contains(&name));
    }
}

#[laravel::test]
async fn sign_in_is_correlated_and_fails_closed_on_audit_error(app: Application) -> laravel::Result<()> {
    let user = app::models::User::factory().create().await?;
    let credentials = [("email", user.email.as_str()), ("password", "password")];
    let forged = Uuid::now_v7().to_string();
    let signed = app
        .post("/auth/login")
        .header("x-correlation-id", &forged)
        .header("user-agent", "audit-test")
        .form(credentials)
        .await;
    signed.assert_authenticated_as(&user);
    let id = signed.header("x-correlation-id").unwrap();
    assert_ne!(id, forged);
    let id = Uuid::parse_str(id).unwrap();
    assert_eq!(id.get_version_num(), 7);
    let db = db::connection("landlord")?;
    let actor = user.id;
    assert_eq!(
        db::query!(
            db,
            "SELECT count(*) FROM platform_audit_events WHERE actor_user_id={actor}
        AND correlation_id={id} AND ip IS NOT NULL AND user_agent='audit-test' AND event_type='auth.signin.succeeded'
        AND before_state IS NULL AND after_state IS NULL AND tableoid::regclass::text NOT LIKE '%default'"
        )
        .scalar::<i64>()
        .await?,
        Some(1)
    );
    db::query!(db,"ALTER TABLE platform_audit_events ADD CONSTRAINT reject_test CHECK(event_type<>'auth.signin.succeeded') NOT VALID").statement().await?;
    app.post("/auth/login")
        .form(credentials)
        .await
        .assert_status(500)
        .assert_guest();
    Ok(())
}

/// SEC-21. Exercise the production DDL under an unprivileged role inside a rolled-back fixture.
#[laravel::test]
async fn application_role_can_read_and_append_only(_app: Application) -> laravel::Result<()> {
    use erp_audit_store::Stream;
    let db = db::connection("landlord")?;
    let mut tx = db.begin().await?;
    db::query!(
        tx,
        "DO $$ BEGIN IF to_regrole('erp_app') IS NULL THEN CREATE ROLE erp_app NOLOGIN; END IF; END $$;
        CREATE SCHEMA audit_fixture; SET LOCAL search_path TO audit_fixture;
        GRANT USAGE ON SCHEMA audit_fixture TO erp_app"
    )
    .unprepared()
    .await?;
    Stream::Landlord.install(&mut tx).await?;
    Stream::Tenant.install(&mut tx).await?;
    db::query!(tx, "SET LOCAL ROLE erp_app").statement().await?;
    for table in ["platform_audit_events", "audit_events"] {
        let allowed = db::query!(
            tx,
            "SELECT has_table_privilege({table},'SELECT') AND has_table_privilege({table},'INSERT')
            AND NOT has_table_privilege({table},'UPDATE,DELETE,TRUNCATE')"
        )
        .scalar::<bool>()
        .await?;
        assert_eq!(allowed, Some(true));
    }
    db::query!(tx,"INSERT INTO audit_events(actor_type,correlation_id,event_type,subject_type) VALUES ('system',uuidv7(),'test.insert','test')").statement().await?;
    let error = db::query!(tx, "UPDATE audit_events SET event_type='test.update'")
        .update()
        .await
        .unwrap_err();
    assert!(error.to_string().contains("permission denied"), "{error}");
    tx.rollback().await?;
    Ok(())
}

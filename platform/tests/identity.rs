// SPDX-License-Identifier: AGPL-3.0-or-later
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn generic_failure_and_account_limit(app: Application) {
    let user = User::factory().create().await.unwrap();
    for email in ["missing@example.com", &user.email] {
        for _ in 0..5 {
            app.post("/auth/login")
                .form([("email", email), ("password", "wrong")])
                .await
                .assert_invalid_messages(&[("email", "identity.sign_in_failed")]);
        }
        app.post("/auth/login")
            .form([("email", email), ("password", "wrong")])
            .await
            .assert_status(429);
    }
    let db = db::connection("landlord").unwrap();
    assert_eq!(
        db::query!(
            db,
            "SELECT count(*) FROM platform_audit_events WHERE event_type='security.rate_limited'"
        )
        .scalar::<i64>()
        .await
        .unwrap(),
        Some(2)
    );
}

use laravel::db;
use uuid::Uuid;

async fn tenant(slug: &str, user: Option<u64>) -> laravel::Result<Uuid> {
    let id = Uuid::now_v7();
    let db = db::connection("landlord")?;
    db::query!(
        db,
        "INSERT INTO tenancy_tenants(id,slug,name,status,database_name) VALUES ({id},{slug},{slug},'active',{slug})"
    )
    .statement()
    .await?;
    if let Some(user) = user {
        db::query!(
            db,
            "INSERT INTO identity_memberships(user_id,tenant_id) VALUES ({user},{id})"
        )
        .statement()
        .await?;
    }
    Ok(id)
}

#[laravel::test]
async fn membership_selection_rotates_and_rechecks_sessions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let alpha = tenant("alpha", Some(user.id)).await?;
    let beta = tenant("beta", Some(user.id)).await?;
    tenant("other", None).await?;
    let cookie = &laravel::config().session.cookie;
    let guest = app.get("/auth/login").await;
    guest.assert_ok().assert_inertia().component("auth/Login");
    let login = app
        .post("/auth/login")
        .with_cookies_from(&guest)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/auth/tenants").assert_authenticated_as(&user);
    assert_ne!(guest.cookie(cookie).unwrap(), login.cookie(cookie).unwrap());
    app.get("/auth/tenants")
        .with_cookies_from(&guest)
        .await
        .assert_status(401);
    app.post("/auth/tenants")
        .with_cookies_from(&login)
        .form([("slug", "other")])
        .await
        .assert_status(403);
    let first = app
        .post("/auth/tenants")
        .with_cookies_from(&login)
        .form([("slug", "alpha")])
        .await;
    first.assert_session_has("selected_tenant", alpha);
    let second = app
        .post("/auth/tenants")
        .with_cookies_from(&first)
        .form([("slug", "beta")])
        .await;
    second.assert_session_has("selected_tenant", beta);
    assert_ne!(first.cookie(cookie).unwrap(), second.cookie(cookie).unwrap());
    app.get("/auth/tenants")
        .with_cookies_from(&first)
        .await
        .assert_status(401);
    app.get("/auth/tenants")
        .with_cookies_from(&second)
        .header("host", "beta.localhost")
        .await
        .assert_status(404);
    app.get("/auth/tenants")
        .with_cookies_from(&second)
        .await
        .assert_inertia()
        .component("auth/Tenants")
        .equals("current", "beta")
        .missing("tenants.2")
        .missing("tenants.0.id");
    let db = db::connection("landlord")?;
    db::query!(
        db,
        "UPDATE identity_memberships SET revoked_at=now() WHERE tenant_id={beta}"
    )
    .statement()
    .await?;
    db::query!(db, "UPDATE tenancy_tenants SET status='suspended' WHERE id={alpha}")
        .statement()
        .await?;
    for slug in ["alpha", "beta"] {
        app.post("/auth/tenants")
            .with_cookies_from(&second)
            .form([("slug", slug)])
            .await
            .assert_status(403);
    }
    app.get("/auth/tenants")
        .with_cookies_from(&second)
        .await
        .assert_inertia()
        .equals("tenants", json!([]))
        .equals("current", json!(null));
    app.post("/auth/logout")
        .with_cookies_from(&second)
        .await
        .assert_redirect_to("/auth/login")
        .assert_guest();
    app.get("/auth/tenants")
        .with_cookies_from(&second)
        .await
        .assert_status(401);
    Ok(())
}

#[laravel::test]
async fn privileged_accounts_cannot_use_password_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let alpha = tenant("alpha", Some(user.id)).await?;
    let db = db::connection("landlord")?;
    db::query!(
        db,
        "UPDATE identity_memberships SET is_admin=true WHERE tenant_id={alpha}"
    )
    .statement()
    .await?;
    app.post("/auth/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_guest()
        .assert_invalid_messages(&[("email", "identity.sign_in_failed")]);
    Ok(())
}

#[laravel::test]
async fn ip_limit_survives_changing_accounts(app: Application) {
    for i in 0..20 {
        app.post("/auth/login")
            .form([
                ("email", format!("user{i}@example.com")),
                ("password", "incorrect".to_owned()),
            ])
            .await
            .assert_invalid(&["email"]);
    }
    let blocked = app
        .post("/auth/login")
        .form([("email", "other@example.com"), ("password", "incorrect")])
        .await;
    blocked.assert_status(429);
    assert!(blocked.header("retry-after").is_some());
}

#[laravel::test]
async fn password_changes_revoke_the_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let login = app
        .post("/auth/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_authenticated_as(&user);
    let id = user.id;
    let db = db::connection("landlord")?;
    let hash = laravel::hash::make("different password").await?;
    let replacement = hash.as_str();
    db::query!(db, "UPDATE users SET password={replacement} WHERE id={id}")
        .statement()
        .await?;
    app.get("/auth/tenants")
        .with_cookies_from(&login)
        .await
        .assert_status(401);
    Ok(())
}

#[laravel::test]
async fn elevated_account_loses_existing_password_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let login = app
        .post("/auth/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_authenticated_as(&user);
    let id = user.id;
    let db = db::connection("landlord")?;
    db::query!(db, "UPDATE users SET is_platform_operator=true WHERE id={id}")
        .statement()
        .await?;
    app.get("/auth/tenants")
        .with_cookies_from(&login)
        .await
        .assert_status(401);
    app.post("/auth/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_guest()
        .assert_invalid_messages(&[("email", "identity.sign_in_failed")]);
    Ok(())
}

#[laravel::test]
async fn persistent_failures_trigger_a_cooldown(app: Application) {
    let form = [("email", "unknown@example.com"), ("password", "wrong")];
    for _ in 0..2 {
        app.travel(1.minute());
        for _ in 0..5 {
            app.post("/auth/login").form(form).await.assert_invalid(&["email"]);
        }
    }
    app.travel(1.minute());
    app.post("/auth/login").form(form).await.assert_invalid(&["email"]);
    app.post("/auth/login").form(form).await.assert_status(429);
    app.travel(3.seconds());
    app.post("/auth/login").form(form).await.assert_invalid(&["email"]);
}

#[laravel::test]
async fn enrollment_and_single_use_factors_protect_admin_sessions(app: Application) -> laravel::Result<()> {
    use totp_rs::{Algorithm, Secret, TOTP};
    app.freeze_second();
    let user = User::factory().create().await?;
    let tenant = tenant("protected", Some(user.id)).await?;
    let db = db::connection("landlord")?;
    db::query!(
        db,
        "INSERT INTO identity_mfa_required_tenants(tenant_id) VALUES ({tenant})"
    )
    .statement()
    .await?;
    let credentials = [("email", user.email.as_str()), ("password", "password")];
    let old = app.post("/auth/login").form(credentials).await;
    old.assert_authenticated_as(&user);
    app.post("/auth/tenants")
        .with_cookies_from(&old)
        .form([("slug", "protected")])
        .await
        .assert_status(403);
    let start = app
        .post("/auth/login")
        .form([credentials[0], credentials[1], ("enroll", "true")])
        .await;
    start.assert_guest().assert_redirect_to("/auth/mfa");
    let setup = app.get("/auth/mfa").with_cookies_from(&start).await;
    setup.assert_ok().assert_header("cache-control", "private, no-store");
    let page = setup.assert_inertia();
    let key = page.page().flash["setupKey"].as_str().unwrap();
    let codes = page.page().flash["recoveryCodes"].as_array().unwrap();
    assert_eq!(codes.len(), 10);
    let recovery = codes[0].as_str().unwrap();
    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        0,
        30,
        Secret::Encoded(key.into()).to_bytes().unwrap(),
    )
    .unwrap();
    let code = totp.generate(laravel::now().timestamp().as_second() as u64);
    let confirmed = app
        .post("/auth/mfa")
        .with_cookies_from(&start)
        .form([("password", code.as_str())])
        .await;
    confirmed
        .assert_redirect_to("/auth/tenants")
        .assert_authenticated_as(&user);
    let cookie = &laravel::config().session.cookie;
    assert_ne!(start.cookie(cookie).unwrap(), confirmed.cookie(cookie).unwrap());
    app.get("/auth/mfa").with_cookies_from(&start).await.assert_status(401);
    app.get("/auth/tenants")
        .with_cookies_from(&old)
        .await
        .assert_status(401);
    app.post("/auth/tenants")
        .with_cookies_from(&confirmed)
        .form([("slug", "protected")])
        .await
        .assert_session_has("selected_tenant", tenant);
    let id = user.id;
    let stored = db::query!(db, "SELECT encrypted_secret FROM identity_factors WHERE user_id={id}")
        .scalar::<String>()
        .await?
        .unwrap();
    assert!(!stored.contains(key));
    app.command(&format!("identity:membership {} protected admin", user.email))
        .await
        .assert_successful();
    app.command(&format!("identity:operator {} enable", user.email))
        .await
        .assert_successful();
    app.command(&format!("identity:operator {} disable", user.email))
        .await
        .assert_successful();
    let pending = app.post("/auth/login").form(credentials).await;
    pending.assert_guest().assert_redirect_to("/auth/mfa");
    app.get("/auth/mfa")
        .with_cookies_from(&pending)
        .await
        .assert_inertia()
        .missing_flash("setupKey")
        .missing_flash("recoveryCodes");
    app.get("/auth/tenants")
        .with_cookies_from(&pending)
        .await
        .assert_status(401);
    app.post("/auth/mfa")
        .with_cookies_from(&pending)
        .form([("password", code.as_str())])
        .await
        .assert_guest()
        .assert_invalid(&["password"]);
    app.travel(31.seconds());
    let next = totp.generate(laravel::now().timestamp().as_second() as u64);
    let signed = app
        .post("/auth/mfa")
        .with_cookies_from(&pending)
        .form([("password", next.as_str())])
        .await;
    signed.assert_authenticated_as(&user);
    let selected = app
        .post("/auth/tenants")
        .with_cookies_from(&signed)
        .form([("slug", "protected")])
        .await;
    selected.assert_session_has("selected_tenant", tenant);
    for required in ["false", "true"] {
        app.post("/auth/policy")
            .with_cookies_from(&selected)
            .form([("slug", "protected"), ("required", required)])
            .await
            .assert_redirect_to("/auth/tenants");
        app.get("/auth/tenants")
            .with_cookies_from(&selected)
            .await
            .assert_inertia()
            .equals("tenants.0.required", required == "true");
    }
    let correlation = uuid::Uuid::parse_str(confirmed.header("x-correlation-id").unwrap()).unwrap();
    assert_eq!(
        db::query!(
            db,
            "SELECT count(*) FROM platform_audit_events
        WHERE correlation_id={correlation} AND actor_user_id={id}
        AND event_type IN ('auth.mfa.enrolled','auth.signin.succeeded') AND after_state IS NULL"
        )
        .scalar::<i64>()
        .await?,
        Some(2)
    );
    assert_eq!(
        db::query!(
            db,
            "SELECT count(*) FROM platform_audit_events
        WHERE event_type='cfg.setting.changed' AND actor_user_id={id} AND tenant_id={tenant}
        AND before_state->>'required' <> after_state->>'required'"
        )
        .scalar::<i64>()
        .await?,
        Some(2)
    );
    let rescue = app.post("/auth/login").form(credentials).await;
    app.post("/auth/mfa")
        .with_cookies_from(&rescue)
        .form([("password", recovery)])
        .await
        .assert_authenticated_as(&user);
    let replay = app.post("/auth/login").form(credentials).await;
    app.post("/auth/mfa")
        .with_cookies_from(&replay)
        .form([("password", recovery)])
        .await
        .assert_guest()
        .assert_invalid(&["password"]);
    assert_eq!(
        db::query!(db, "SELECT count(*) FROM identity_recovery_codes")
            .scalar::<i64>()
            .await?,
        Some(9)
    );
    Ok(())
}

#[laravel::test]
async fn mfa_challenges_expire_and_limit_attempts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let credentials = [
        ("email", user.email.as_str()),
        ("password", "password"),
        ("enroll", "true"),
    ];
    let first = app.post("/auth/login").form(credentials).await;
    let second = app.post("/auth/login").form(credentials).await;
    for _ in 0..5 {
        app.post("/auth/mfa")
            .with_cookies_from(&first)
            .form([("password", "invalid")])
            .await
            .assert_guest()
            .assert_invalid(&["password"]);
    }
    app.post("/auth/mfa")
        .with_cookies_from(&second)
        .form([("password", "invalid")])
        .await
        .assert_status(429);
    app.travel(5.minutes());
    app.get("/auth/mfa").with_cookies_from(&second).await.assert_status(401);
    app.post("/auth/mfa")
        .with_cookies_from(&second)
        .form([("password", "invalid")])
        .await
        .assert_status(401);
    Ok(())
}

#[laravel::test]
async fn password_rotation_cancels_pending_setup(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = user.id;
    let pending = app
        .post("/auth/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("enroll", "true"),
        ])
        .await;
    pending.assert_redirect_to("/auth/mfa");
    let db = db::connection("landlord")?;
    let hash = laravel::hash::make("changed password").await?;
    let replacement = hash.as_str();
    db::query!(db, "UPDATE users SET password={replacement} WHERE id={id}")
        .statement()
        .await?;
    app.get("/auth/mfa")
        .with_cookies_from(&pending)
        .await
        .assert_status(401);
    app.post("/auth/mfa")
        .with_cookies_from(&pending)
        .form([("password", "000000")])
        .await
        .assert_status(401);
    Ok(())
}

#[laravel::test]
async fn failed_recovery_insert_rolls_back_enrollment(app: Application) -> laravel::Result<()> {
    use totp_rs::{Algorithm, Secret, TOTP};
    let user = User::factory().create().await?;
    let pending = app
        .post("/auth/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("enroll", "true"),
        ])
        .await;
    let setup = app.get("/auth/mfa").with_cookies_from(&pending).await;
    let page = setup.assert_inertia();
    let key = page.page().flash["setupKey"].as_str().unwrap();
    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        0,
        30,
        Secret::Encoded(key.into()).to_bytes().unwrap(),
    )
    .unwrap();
    let code = totp.generate(laravel::now().timestamp().as_second() as u64);
    let db = db::connection("landlord")?;
    db::query!(
        db,
        "ALTER TABLE identity_recovery_codes ADD CONSTRAINT reject_for_test CHECK (false)"
    )
    .statement()
    .await?;
    app.post("/auth/mfa")
        .with_cookies_from(&pending)
        .form([("password", code.as_str())])
        .await
        .assert_status(500);
    assert_eq!(
        db::query!(db, "SELECT count(*) FROM identity_factors")
            .scalar::<i64>()
            .await?,
        Some(0)
    );
    Ok(())
}

#[laravel::test]
async fn legacy_privileges_must_be_removed_before_first_enrollment(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = user.id;
    tenant("legacy", Some(id)).await?;
    let db = db::connection("landlord")?;
    db::query!(db, "UPDATE users SET is_platform_operator=true WHERE id={id}")
        .update()
        .await?;
    db::query!(db, "UPDATE identity_memberships SET is_admin=true WHERE user_id={id}")
        .update()
        .await?;
    let email = user.email.as_str();
    let credentials = [("email", email), ("password", "password"), ("enroll", "true")];
    app.post("/auth/login")
        .form(credentials)
        .await
        .assert_guest()
        .assert_invalid(&["email"]);
    app.command(&format!("identity:operator {email} disable"))
        .await
        .assert_successful();
    app.post("/auth/login")
        .form(credentials)
        .await
        .assert_guest()
        .assert_invalid(&["email"]);
    app.command(&format!("identity:membership {email} legacy revoked"))
        .await
        .assert_successful();
    app.post("/auth/login")
        .form(credentials)
        .await
        .assert_guest()
        .assert_redirect_to("/auth/mfa");
    app.command(&format!("identity:membership {email} legacy admin"))
        .await
        .assert_failed();
    Ok(())
}

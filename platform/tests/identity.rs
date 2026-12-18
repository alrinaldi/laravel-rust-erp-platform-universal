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

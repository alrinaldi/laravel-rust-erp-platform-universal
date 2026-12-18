// SPDX-License-Identifier: AGPL-3.0-or-later
use app::models::User;
use laravel::{db, mail, mail::Message, testing::prelude::*};

const NEW: &str = "copper river paddle 46";
fn fields<'a>(email: &'a str, code: &'a str, password: &'a str) -> [(&'static str, &'a str); 4] {
    [
        ("email", email),
        ("current_password", code),
        ("password", password),
        ("password_confirmation", password),
    ]
}

#[laravel::test]
async fn resets_are_generic_single_use_and_revoke_sessions(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let email = user.email.as_str();
    let old = app
        .post("/auth/login")
        .form([("email", email), ("password", "password")])
        .await;
    old.assert_authenticated_as(&user);
    app.get("/auth/forgot").await.assert_inertia().component("auth/Forgot");
    app.get("/auth/reset").await.assert_inertia().component("auth/Reset");
    for address in ["nobody@example.com", email] {
        app.post("/auth/forgot")
            .form([("email", address)])
            .await
            .assert_redirect_to("/auth/reset");
    }
    mail.assert_queued_times::<Message>(1)
        .assert_queued_to::<Message>(email);
    let messages = mail.queued::<Message>();
    let code = messages[0].text().unwrap().lines().last().unwrap();
    assert_eq!(code.len(), 32);
    let landlord = db::connection("landlord")?;
    let hash = db::query!(landlord, "SELECT digest FROM identity_password_resets")
        .scalar::<String>()
        .await?
        .unwrap();
    assert_ne!(hash, code);
    app.post("/auth/reset")
        .form(fields("other@example.com", code, NEW))
        .await
        .assert_invalid(&["email"]);
    for weak in ["short", "Password1234", "123456789012", &"é".repeat(37)] {
        app.post("/auth/reset")
            .form(fields(email, code, weak))
            .await
            .assert_invalid(&["password"]);
    }
    app.post("/auth/reset")
        .form(fields(email, code, NEW))
        .await
        .assert_redirect_to("/auth/login");
    app.post("/auth/reset")
        .form(fields(email, code, NEW))
        .await
        .assert_invalid(&["email"]);
    app.get("/auth/tenants")
        .with_cookies_from(&old)
        .await
        .assert_status(401);
    app.post("/auth/login")
        .form([("email", email), ("password", NEW)])
        .await
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn invitation_is_idempotent_codes_expire_and_resends_replace_old_codes(app: Application) {
    let mail = mail::fake();
    let email = "invite@example.com";
    for _ in 0..2 {
        app.command("identity:invite invite@example.com --name Sample")
            .await
            .assert_successful();
    }
    mail.assert_queued_times::<Message>(1);
    let messages = mail.queued::<Message>();
    let code = messages[0].text().unwrap().lines().last().unwrap();
    app.travel(30.minutes());
    app.post("/auth/reset")
        .form(fields(email, code, NEW))
        .await
        .assert_invalid(&["email"]);
    for _ in 0..3 {
        app.post("/auth/forgot")
            .form([("email", email)])
            .await
            .assert_redirect_to("/auth/reset");
    }
    app.post("/auth/forgot")
        .form([("email", email)])
        .await
        .assert_status(429);
    let messages = mail.queued::<Message>();
    let previous = messages[2].text().unwrap().lines().last().unwrap();
    let latest = messages[3].text().unwrap().lines().last().unwrap();
    app.post("/auth/reset")
        .form(fields(email, previous, NEW))
        .await
        .assert_invalid(&["email"]);
    app.post("/auth/reset")
        .form(fields(email, latest, NEW))
        .await
        .assert_redirect_to("/auth/login");
    app.post("/auth/login")
        .form([("email", email), ("password", NEW)])
        .await
        .assert_authenticated();
}

#[laravel::test]
async fn concurrent_submissions_only_consume_one_code(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let email = user.email.as_str();
    app.post("/auth/forgot")
        .form([("email", email)])
        .await
        .assert_redirect_to("/auth/reset");
    let messages = mail.queued::<Message>();
    let code = messages[0].text().unwrap().lines().last().unwrap();
    let submit = async |value: &str| app.post("/auth/reset").form(fields(email, code, value)).await;
    let (a, b) = tokio::join!(submit(NEW), submit("silver bicycle sunset 82"));
    let (success, replay) = if a.session("status").is_some() { (a, b) } else { (b, a) };
    success
        .assert_redirect_to("/auth/login")
        .assert_session_has("status", "identity.password_changed");
    replay.assert_invalid(&["email"]);
    Ok(())
}

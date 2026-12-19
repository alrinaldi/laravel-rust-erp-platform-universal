// SPDX-License-Identifier: AGPL-3.0-or-later
//! M1 S3 — tenancy (ADR-008). Security test ids refer to docs/SECURITY_BASELINE.md §9.
//! Needs PostgreSQL with TENANT_DATABASE_URL and TENANCY_ADMIN_DATABASE_URL (see .env.example).
// Helpers outside #[test] functions are not covered by clippy.toml's allow-expect-in-tests.
#![allow(clippy::expect_used)]
use erp_tenancy::contracts::{find_by_slug, tenant_scope, with_tenant};
use laravel::config::database::ConnectionConfig;
use laravel::db::{self, AssertSqlSafe};
use laravel::queue::{IntoMiddleware, Queueable, job};
use laravel::testing::prelude::*;

/// A fresh slug per test, so tests can run in parallel against real tenant databases.
fn unique_slug() -> String {
    let id = uuid::Uuid::now_v7().simple().to_string();
    format!("t{}", &id[20..32])
}

async fn provision(app: &Application, slug: &str) {
    app.command(&format!(
        "tenants:provision {slug} --name Test --domain {slug}.localhost"
    ))
    .await
    .assert_successful();
}

/// Tenant databases live outside the test transaction, so drop them explicitly.
async fn drop_tenant_database(slug: &str) {
    let url = laravel::config()
        .section::<erp_tenancy::TenancyConfig>()
        .admin_database_url
        .clone()
        .expect("TENANCY_ADMIN_DATABASE_URL");
    let admin = db::manager()
        .connect(ConnectionConfig::new(url))
        .expect("admin connection");
    let sql = format!("DROP DATABASE IF EXISTS \"erp_t_{slug}\" WITH (FORCE)");
    admin
        .query(AssertSqlSafe(sql))
        .statement()
        .await
        .expect("drop tenant database");
}

#[laravel::test]
async fn provisioning_creates_an_isolated_tenant_database(app: Application) {
    let slug = unique_slug();
    provision(&app, &slug).await;

    let record = find_by_slug(&slug.parse().unwrap())
        .await
        .unwrap()
        .expect("landlord record");
    assert_eq!(record.database_name, format!("erp_t_{slug}"));

    let tenant = db::connection(&format!("tenant_{slug}")).unwrap();
    let identity: Option<String> = db::query!(tenant, "SELECT tenant_slug FROM tenancy_tenant_meta WHERE id = 1")
        .scalar::<String>()
        .await
        .unwrap();
    assert_eq!(identity.as_deref(), Some(slug.as_str()));

    let landlord = db::connection("landlord").unwrap();
    let absent: Option<bool> = db::query!(landlord, "SELECT to_regclass('public.tenancy_tenant_meta') IS NULL")
        .scalar::<bool>()
        .await
        .unwrap();
    assert_eq!(
        absent,
        Some(true),
        "tenant tables must not exist in the landlord database"
    );

    app.command(&format!(
        "tenants:provision {slug} --name Again --domain other-{slug}.localhost"
    ))
    .await
    .assert_failed();
    drop_tenant_database(&slug).await;
}

/// SEC-01, SEC-02, SEC-13: the tenant comes from the host via the landlord registry.
#[laravel::test]
async fn requests_are_scoped_to_the_tenant_of_their_host(app: Application) {
    let (alpha, beta) = (unique_slug(), unique_slug());
    provision(&app, &alpha).await;
    provision(&app, &beta).await;

    app.get("/tenant/up")
        .header("host", format!("{alpha}.localhost"))
        .await
        .assert_ok()
        .assert_json(json!({ "tenant": alpha, "status": "ok" }));
    app.get("/tenant/up")
        .header("host", format!("{beta}.localhost:8000"))
        .await
        .assert_ok()
        .assert_json(json!({ "tenant": beta, "status": "ok" }));
    app.get("/tenant/up")
        .header("host", "unknown.localhost")
        .await
        .assert_status(404);
    app.get("/tenant/up?tenant=".to_owned() + &alpha)
        .await
        .assert_status(404);

    drop_tenant_database(&alpha).await;
    drop_tenant_database(&beta).await;
}

/// A database whose identity row names another tenant is never served.
#[laravel::test]
async fn a_database_that_belongs_to_another_tenant_is_rejected(app: Application) {
    let slug = unique_slug();
    provision(&app, &slug).await;
    // Use the registered connection: the test harness keeps each connection's writes in the test
    // transaction, so a separate session would not see the tenant tables.
    let tenant = db::connection(&format!("tenant_{slug}")).unwrap();
    tenant
        .query("UPDATE tenancy_tenant_meta SET tenant_slug = 'someoneelse' WHERE id = 1")
        .statement()
        .await
        .unwrap();

    app.get("/tenant/up")
        .header("host", format!("{slug}.localhost"))
        .await
        .assert_status(404);
    drop_tenant_database(&slug).await;
}

#[derive(Queueable)]
struct WhoAmI {
    correlation: String,
    expected: String,
}

#[job]
impl WhoAmI {
    fn middleware(&self) -> impl IntoMiddleware {
        tenant_scope
    }

    async fn handle(self) -> laravel::Result<()> {
        if laravel::context::get::<String>("correlation_id").as_deref() != Some(self.correlation.as_str()) {
            return Err(laravel::Error::msg("job lost correlation"));
        }
        let seen = db::query!("SELECT tenant_slug FROM tenancy_tenant_meta WHERE id = 1")
            .scalar::<String>()
            .await?;
        if seen.as_deref() == Some(self.expected.as_str()) {
            Ok(())
        } else {
            Err(laravel::Error::msg(format!(
                "job ran in {seen:?}, expected {}",
                self.expected
            )))
        }
    }
}

/// SEC-17, SEC-18: jobs run in the dispatching tenant's database; without a tenant they fail.
#[laravel::test]
async fn jobs_run_in_their_tenant_and_fail_without_one(app: Application) {
    let slug = unique_slug();
    provision(&app, &slug).await;
    let record = find_by_slug(&slug.parse().unwrap()).await.unwrap().unwrap();

    let correlation = erp_kernel::CorrelationId::new();
    laravel::context::add("correlation_id", correlation);
    let inside = with_tenant(&record, async {
        WhoAmI {
            correlation: correlation.to_string(),
            expected: slug.clone(),
        }
        .dispatch()
        .await
    })
    .await
    .unwrap();
    assert!(inside.is_ok(), "job inside the tenant scope: {inside:?}");

    assert!(
        erp_tenancy::contracts::current_tenant().is_none(),
        "with_tenant must restore the context"
    );
    let outside = WhoAmI {
        correlation: correlation.to_string(),
        expected: slug.clone(),
    }
    .dispatch()
    .await;
    assert!(outside.is_err(), "a job without a tenant must fail");

    drop(app);
    drop_tenant_database(&slug).await;
}

/// The real configuration (no test override of DB_CONNECTION): queries outside a tenant scope fail.
fn fail_closed_app() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("DB_CONNECTION", "no_tenant_selected"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("QUEUE_CONNECTION", "sync"),
        ])
        .create()
}

#[laravel::test(app = fail_closed_app)]
async fn unscoped_queries_fail_closed() {
    let result = db::query!("SELECT 1").scalar::<i32>().await;
    assert!(
        result.is_err(),
        "a query outside any tenant scope must not reach a database"
    );
    assert!(
        db::connection("landlord").is_ok(),
        "the landlord stays reachable by name"
    );
}

/// SEC-03/04/16. A shared global user may enter both tenants, but credentials never cross hosts.
#[laravel::test]
async fn workspace_tickets_and_cookies_are_scoped_to_one_host(app: Application) -> laravel::Result<()> {
    let user = app::models::User::factory().create().await?;
    let email = user.email.as_str();
    let (a, b) = (unique_slug(), unique_slug());
    eprintln!("workspace test databases erp_t_{a} erp_t_{b}");
    let host = format!("{a}.localhost");
    let other = format!("{b}.localhost");
    for slug in [&a, &b] {
        provision(&app, slug).await;
        app.command(&format!("identity:membership {email} {slug} member"))
            .await
            .assert_successful();
    }
    app.command(&format!("identity:membership {email} {a} admin"))
        .await
        .assert_failed();
    app.command(&format!("identity:operator {email} enable"))
        .await
        .assert_failed();
    let login = app
        .post("/auth/login")
        .form([("email", email), ("password", "password")])
        .await;
    let selected = app
        .post("/auth/tenants")
        .with_cookies_from(&login)
        .form([("slug", &a)])
        .await;
    selected.assert_redirect_to("/auth/tenants");
    app.post("/auth/policy")
        .with_cookies_from(&selected)
        .form([("slug", a.as_str()), ("required", "true")])
        .await
        .assert_status(403);
    let issued = app
        .post("/auth/open")
        .with_cookies_from(&selected)
        .header("x-inertia", "true")
        .await;
    issued.assert_status(409);
    let url = issued.header("x-inertia-location").unwrap();
    let (destination, code) = url.split_once('#').unwrap();
    assert_eq!(
        destination,
        format!(
            "{}/workspace/enter",
            laravel::config().app.url.replace("localhost", &host)
        )
    );
    let form = [("email", email), ("password", code)];
    app.post("/workspace/enter")
        .header("host", &other)
        .form(form)
        .await
        .assert_status(403);
    app.get("/workspace/enter")
        .header("host", &host)
        .await
        .assert_inertia()
        .component("auth/Enter");
    let workspace = app.post("/workspace/enter").header("host", &host).form(form).await;
    workspace
        .assert_authenticated_as(&user)
        .assert_redirect_to("/workspace/home");
    app.post("/workspace/enter")
        .header("host", &host)
        .form(form)
        .await
        .assert_status(403);
    app.get("/workspace/home")
        .header("host", &host)
        .with_cookies_from(&workspace)
        .await
        .assert_inertia()
        .component("auth/Workspace")
        .equals("navigation", json!(["overview"]))
        .missing("permissions")
        .has_count("companies", 0);
    // SEC-12. Only explicit grants can be selected, even with a known company UUID.
    for action in [
        "company AC Acme Asia/Jakarta IDR".to_string(),
        "company BC Beta UTC USD".to_string(),
        "unit AC HQ Jakarta site".to_string(),
        "unit AC WH Stock warehouse --parent HQ".to_string(),
        "unit BC HQ Secret site".to_string(),
        format!("access AC {email} grant"),
    ] {
        let (command, args) = action.split_once(' ').unwrap();
        app.command(&format!("organization:{command} {a} {args}"))
            .await
            .assert_successful();
    }
    let tenant = db::connection(&format!("tenant_{a}"))?;
    let ids = db::query!(tenant, "SELECT id FROM org_companies ORDER BY code")
        .select()
        .await?;
    let ac = ids[0].try_get::<uuid::Uuid>("id")?.to_string();
    let bc = ids[1].try_get::<uuid::Uuid>("id")?.to_string();
    app.post("/workspace/company")
        .header("host", &host)
        .with_cookies_from(&workspace)
        .form([("company", &bc)])
        .await
        .assert_status(404);
    let chosen = app
        .post("/workspace/company")
        .header("host", &host)
        .with_cookies_from(&workspace)
        .form([("company", &ac)])
        .await;
    chosen.assert_redirect_to("/workspace/home");
    let cookie = &laravel::config().session.cookie;
    assert_ne!(workspace.cookie(cookie).unwrap(), chosen.cookie(cookie).unwrap());
    app.get("/workspace/home?view=organization&q=Stock&sort=name&page=400")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .await
        .assert_inertia()
        .equals("navigation", json!(["overview", "organization"]))
        .equals("view", "organization")
        .has_count("units", 1)
        .equals("units.0.code", "WH")
        .equals("page", 1);
    app.get("/workspace/home?view=access")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .await
        .assert_inertia()
        .equals("view", "overview");
    app.get("/workspace/home")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .await
        .assert_inertia()
        .has_count("companies", 1)
        .equals("current", &ac)
        .has_count("units", 2)
        .equals("units.0.name", "Jakarta")
        .equals("units.1.depth", 1)
        .has_count("delegation", 0)
        .equals("assignments", json!(null));
    app.post("/workspace/roles")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .form([
            ("company", ac.as_str()),
            ("email", email),
            ("role", "manager"),
            ("action", "grant"),
        ])
        .await
        .assert_status(403);
    app.command(&format!("organization:access {a} AC {email} revoke"))
        .await
        .assert_successful();
    app.get("/workspace/home")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .await
        .assert_inertia()
        .has_count("companies", 0)
        .has_count("units", 0)
        .equals("current", json!(null));
    app.get("/workspace/home")
        .header("host", &other)
        .with_cookies_from(&chosen)
        .await
        .assert_status(403);
    app.get("/auth/tenants")
        .with_cookies_from(&chosen)
        .await
        .assert_status(404);
    app.get("/workspace/home")
        .header("host", &host)
        .with_cookies_from(&issued)
        .await
        .assert_status(403);
    let switched = app
        .post("/auth/tenants")
        .with_cookies_from(&issued)
        .form([("slug", &b)])
        .await;
    switched.assert_redirect_to("/auth/tenants");
    app.get("/workspace/home")
        .header("host", &host)
        .with_cookies_from(&workspace)
        .await
        .assert_status(401);
    let second = app
        .post("/auth/open")
        .with_cookies_from(&switched)
        .header("x-inertia", "true")
        .await;
    let expired = second.header("x-inertia-location").unwrap().split_once('#').unwrap().1;
    app.travel(61.seconds());
    app.post("/workspace/enter")
        .header("host", &other)
        .form([("email", email), ("password", expired)])
        .await
        .assert_status(403);
    app.command(&format!("identity:membership {email} {b} revoked"))
        .await
        .assert_successful();
    app.post("/auth/open")
        .with_cookies_from(&second)
        .await
        .assert_status(403);
    drop_tenant_database(&a).await;
    drop_tenant_database(&b).await;
    Ok(())
}

/// SEC-14. Test the database constraint independently from command validation.
#[laravel::test]
async fn company_tree_enforces_parent_scope_and_version(app: Application) -> laravel::Result<()> {
    let slug = unique_slug();
    provision(&app, &slug).await;
    let record = find_by_slug(&slug.parse().unwrap()).await?.unwrap();
    let result = with_tenant(&record, async {
        use erp_organization::contracts as org;
        assert!(org::create_company("A", "Alpha", "Invalid/Zone", "IDR").await.is_err());
        org::create_company("A", "Alpha", "Asia/Jakarta", "IDR").await?;
        org::create_company("B", "Beta", "UTC", "USD").await?;
        org::create_unit("A", "HQ", "Main", "business_unit", None).await?;
        assert!(
            org::create_unit("B", "HR", "People", "department", Some("HQ".into()))
                .await
                .is_err()
        );
        let error = db::query!(
            "INSERT INTO org_units(company_id,parent_id,code,name,kind)
            SELECT c.id,u.id,'HR','People','department' FROM org_companies c CROSS JOIN org_units u
            WHERE c.code='B' AND u.code='HQ'"
        )
        .statement()
        .await
        .unwrap_err();
        assert!(error.to_string().contains("fk_org_units__parent"), "{error}");
        org::rename_unit("A", "HQ", "New", 0).await?;
        assert!(org::rename_unit("A", "HQ", "Stale", 0).await.is_err());
        assert_eq!(
            db::query!("SELECT name FROM org_units")
                .scalar::<String>()
                .await?
                .as_deref(),
            Some("New")
        );
        Ok::<(), laravel::Error>(())
    })
    .await?;
    drop_tenant_database(&slug).await;
    result
}

/// SEC-12/15/16. No membership shortcut, no implicit descendants across a site boundary.
#[laravel::test]
async fn delegation_is_limited_to_the_assigners_permissions_and_site(app: Application) -> laravel::Result<()> {
    use erp_authorization::contracts::{Actor, Role, change, directory, operator_change};
    use erp_organization::contracts as org;
    let slug = unique_slug();
    provision(&app, &slug).await;
    let record = find_by_slug(&slug.parse().unwrap()).await?.unwrap();
    let result = with_tenant(&record, async {
        let actor = Actor {
            user: 1,
            verified: true,
        };
        let recipient = Actor {
            user: 2,
            verified: false,
        };
        org::create_company("A", "Alpha", "UTC", "USD").await?;
        org::create_company("B", "Beta", "UTC", "USD").await?;
        let a = org::company_id("A").await?;
        let b = org::company_id("B").await?;
        org::create_unit("A", "HQ", "Headquarters", "site", None).await?;
        org::create_unit("A", "WH", "Warehouse", "warehouse", Some("HQ".into())).await?;
        org::create_unit("A", "SUB", "Separate", "site", Some("HQ".into())).await?;
        org::create_unit("B", "HQ", "Other", "site", None).await?;
        let hq = Some("HQ");
        assert!(directory(actor, Some(a)).await?.companies.is_empty());
        operator_change("A", hq, actor.user, Role::Delegator, true).await?;
        assert!(change(actor, a, hq, 2, Role::Manager, true).await.is_err());
        assert!(change(actor, a, None, 2, Role::Reader, true).await.is_err());
        assert!(change(actor, a, Some("SUB"), 2, Role::Reader, true).await.is_err());
        assert!(change(actor, b, hq, 2, Role::Reader, true).await.is_err());
        assert!(
            change(
                Actor {
                    verified: false,
                    ..actor
                },
                a,
                hq,
                2,
                Role::Reader,
                true
            )
            .await
            .is_err()
        );
        assert!(directory(recipient, Some(a)).await?.companies.is_empty());
        for _ in 0..2 {
            change(actor, a, hq, 2, Role::Reader, true).await?;
        }
        let visible = directory(recipient, Some(a)).await?;
        assert_eq!(
            visible.units.iter().map(|u| u.code.as_str()).collect::<Vec<_>>(),
            ["HQ", "WH"]
        );
        assert!(visible.delegation.is_empty());
        assert!(visible.assignments.is_none());
        assert!(directory(recipient, Some(b)).await?.units.is_empty());
        operator_change("A", hq, actor.user, Role::Manager, true).await?;
        operator_change("A", None, 3, Role::Manager, true).await?;
        let manager = directory(actor, Some(a)).await?;
        assert_eq!(manager.assignments.unwrap().len(), 3);
        assert_eq!(manager.delegation.len(), 1);
        change(actor, a, hq, 2, Role::Reader, false).await?;
        assert!(directory(recipient, Some(a)).await?.companies.is_empty());
        operator_change("A", hq, 1, Role::Manager, false).await?;
        operator_change("A", hq, 1, Role::Delegator, false).await?;
        assert!(change(actor, a, hq, 2, Role::Reader, true).await.is_err());
        Ok::<(), laravel::Error>(())
    })
    .await?;
    drop_tenant_database(&slug).await;
    result
}

/// SEC-15 through the real host-bound, MFA-verified workspace, including a forged role.
#[laravel::test(app=document_app)]
async fn m1_demo_verified_delegator_can_only_grant_permitted_roles(app: Application) -> laravel::Result<()> {
    use totp_rs::{Algorithm, Secret, TOTP};
    let actor = app::models::User::factory().create().await?;
    let target = app::models::User::factory().create().await?;
    let email = actor.email.as_str();
    let slug = unique_slug();
    let host = format!("{slug}.localhost");
    eprintln!("role test database erp_t_{slug}");
    provision(&app, &slug).await;
    for member in [email, target.email.as_str()] {
        app.command(&format!("identity:membership {member} {slug} member"))
            .await
            .assert_successful();
    }
    app.command(&format!("organization:company {slug} A Alpha UTC USD"))
        .await
        .assert_successful();
    let grant = format!("organization:access {slug} A {email} grant --role delegator");
    app.command(&grant).await.assert_failed();
    let start = app
        .post("/auth/login")
        .form([("email", email), ("password", "password"), ("enroll", "true")])
        .await;
    let setup = app.get("/auth/mfa").with_cookies_from(&start).await;
    let key = setup.assert_inertia().page().flash["setupKey"]
        .as_str()
        .unwrap()
        .to_owned();
    let totp = TOTP::new(Algorithm::SHA1, 6, 0, 30, Secret::Encoded(key).to_bytes().unwrap()).unwrap();
    let code = totp.generate(laravel::now().timestamp().as_second() as u64);
    let login = app
        .post("/auth/mfa")
        .with_cookies_from(&start)
        .form([("password", code.as_str())])
        .await;
    app.command(&grant).await.assert_successful();
    let selected = app
        .post("/auth/tenants")
        .with_cookies_from(&login)
        .form([("slug", &slug)])
        .await;
    let issued = app
        .post("/auth/open")
        .with_cookies_from(&selected)
        .header("x-inertia", "true")
        .await;
    let ticket = issued.header("x-inertia-location").unwrap().split_once('#').unwrap().1;
    let workspace = app
        .post("/workspace/enter")
        .header("host", &host)
        .form([("email", email), ("password", ticket)])
        .await;
    let tenant = db::connection(&format!("tenant_{slug}"))?;
    let company = db::query!(tenant, "SELECT id FROM org_companies")
        .scalar::<uuid::Uuid>()
        .await?
        .unwrap()
        .to_string();
    let chosen = app
        .post("/workspace/company")
        .header("host", &host)
        .with_cookies_from(&workspace)
        .form([("company", &company)])
        .await;
    app.get("/workspace/home")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .await
        .assert_inertia()
        .equals("navigation", json!(["overview", "organization", "access"]))
        .equals("delegation.0.roles", json!(["reader", "delegator"]));
    for (role, action, count) in [("manager", "grant", 0), ("reader", "grant", 1), ("reader", "revoke", 0)] {
        let response = app
            .post("/workspace/roles")
            .header("host", &host)
            .with_cookies_from(&chosen)
            .form([
                ("company", company.as_str()),
                ("role", role),
                ("email", target.email.as_str()),
                ("action", action),
                ("site", ""),
            ])
            .await;
        if role == "manager" {
            response.assert_status(403);
        } else {
            response.assert_redirect_to("/workspace/home?view=access");
        }
        let request_id = uuid::Uuid::parse_str(response.header("x-correlation-id").unwrap()).unwrap();
        let user = target.id;
        let actor_id = actor.id;
        if role == "manager" {
            assert_eq!(
                db::query!(
                    tenant,
                    "SELECT count(*) FROM audit_events WHERE event_type='security.access_denied'
                AND actor_user_id={actor_id} AND correlation_id={request_id}"
                )
                .scalar::<i64>()
                .await?,
                Some(1)
            );
        }
        let event = if action == "grant" {
            "iam.role.assigned"
        } else {
            "iam.role.unassigned"
        };
        assert_eq!(
            db::query!(
                tenant,
                "SELECT count(*) FROM audit_events WHERE correlation_id={request_id}
            AND actor_user_id={actor_id} AND subject_id={user}::bigint::text AND event_type={event}
            AND company_id={company}::text::uuid AND tenant_id IS NOT NULL
            AND coalesce(before_state,after_state)->>'role'='reader'"
            )
            .scalar::<i64>()
            .await?,
            Some(i64::from(role == "reader"))
        );
        assert_eq!(
            db::query!(tenant, "SELECT count(*) FROM iam_role_assignments WHERE user_id={user}")
                .scalar::<i64>()
                .await?,
            Some(count)
        );
    }
    let fields = [
        ("company", company.as_str()),
        ("currency", "JPY"),
        ("timezone", "Asia/Tokyo"),
        ("locale", "en"),
        ("lock_version", "0"),
    ];
    app.post("/workspace/settings")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .form(fields)
        .await
        .assert_status(403);
    app.command(&format!(
        "organization:access {slug} A {email} grant --role configurator"
    ))
    .await
    .assert_successful();
    let mut wrong = fields;
    wrong[0] = ("company", "00000000-0000-0000-0000-000000000000");
    app.post("/workspace/settings")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .form(wrong)
        .await
        .assert_status(403);
    let mut invalid = fields;
    invalid[1] = ("currency", "ZZZ");
    app.post("/workspace/settings")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .form(invalid)
        .await
        .assert_status(422);
    let response = app
        .post("/workspace/settings")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .form(fields)
        .await;
    response.assert_redirect_to("/workspace/home?view=settings");
    app.post("/workspace/settings")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .form(fields)
        .await
        .assert_status(409);
    app.get("/workspace/home?view=settings")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .await
        .assert_inertia()
        .equals("view", "settings")
        .equals("locale", "en")
        .equals("companies.0.timezone", "Asia/Tokyo")
        .equals("settings.policy.code", "JPY")
        .equals("settings.policy.minor_units", 0)
        .equals("settings.example", "1235")
        .equals("companies.0.lock_version", 1);
    let who = actor.id;
    assert_eq!(
        db::query!(
            tenant,
            "SELECT count(*) FROM audit_events WHERE event_type='cfg.setting.changed'
        AND actor_user_id={who} AND company_id={company}::text::uuid
        AND before_state->>'currency'='USD' AND after_state->>'currency'='JPY'"
        )
        .scalar::<i64>()
        .await?,
        Some(1)
    );
    app.command(&format!(
        "organization:access {slug} A {email} revoke --role configurator"
    ))
    .await
    .assert_successful();
    app.get("/workspace/home?view=settings")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .await
        .assert_inertia()
        .equals("view", "overview")
        .equals("settings", json!(null));

    let attachment = Box::pin(document_journey(&app, &slug, email, &company, &chosen)).await?;
    // SEC-13. The same MFA session and company code in another tenant must
    // resolve to its own directory, settings and roles, even with Alpha's UUID.
    let other = unique_slug();
    let other_host = format!("{other}.localhost");
    eprintln!("second demo database erp_t_{other}");
    provision(&app, &other).await;
    for command in [
        format!("identity:membership {email} {other} member"),
        format!("organization:company {other} A Beta"),
        format!("organization:unit {other} A HQ Bandung site"),
        format!("organization:access {other} A {email} grant"),
    ] {
        app.command(&command).await.assert_successful();
    }
    for tenant in [&slug, &other] {
        app.command(&format!("tenants:migrate --tenant {tenant}"))
            .await
            .assert_successful()
            .assert_error_output_contains(&format!("Tenant `{tenant}`: 0 migration(s) ran."));
    }
    let switched = app
        .post("/auth/tenants")
        .with_cookies_from(&issued)
        .form([("slug", &other)])
        .await;
    switched.assert_redirect_to("/auth/tenants");
    app.get("/workspace/home")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .await
        .assert_status(401);
    let opened = app
        .post("/auth/open")
        .with_cookies_from(&switched)
        .header("x-inertia", "true")
        .await;
    let ticket = opened.header("x-inertia-location").unwrap().split_once('#').unwrap().1;
    let beta = app
        .post("/workspace/enter")
        .header("host", &other_host)
        .form([("email", email), ("password", ticket)])
        .await;
    beta.assert_authenticated_as(&actor);
    app.post("/workspace/company")
        .header("host", &other_host)
        .with_cookies_from(&beta)
        .form([("company", &company)])
        .await
        .assert_status(404);
    let directory = app
        .get("/workspace/home")
        .header("host", &other_host)
        .with_cookies_from(&beta)
        .await;
    let page = directory.assert_inertia();
    page.has_count("companies", 1).equals("companies.0.name", "Beta");
    let beta_id = page.page().props["companies"][0]["id"].as_str().unwrap();
    let selected_beta = app
        .post("/workspace/company")
        .header("host", &other_host)
        .with_cookies_from(&beta)
        .form([("company", beta_id)])
        .await;
    app.get("/workspace/home?view=settings")
        .header("host", &other_host)
        .with_cookies_from(&selected_beta)
        .await
        .assert_inertia()
        .equals("current", beta_id)
        .equals("locale", "id")
        .equals("companies.0.currency", "IDR")
        .equals("companies.0.timezone", "Asia/Jakarta")
        .equals("navigation", json!(["overview", "organization"]))
        .equals("settings", json!(null))
        .has_count("units", 1)
        .equals("units.0.name", "Bandung");
    app.command(&format!("organization:access {other} A {email} grant --role archivist"))
        .await
        .assert_successful();
    app.get("/workspace/notifications")
        .header("host", &other_host)
        .with_cookies_from(&selected_beta)
        .await
        .assert_inertia()
        .has_count("messages", 0)
        .equals("preferences.enabled", true);
    app.get(format!("/workspace/documents/download?id={attachment}"))
        .header("host", &other_host)
        .with_cookies_from(&selected_beta)
        .await
        .assert_status(404);
    drop_tenant_database(&other).await;
    drop_tenant_database(&slug).await;
    Ok(())
}

#[laravel::test]
async fn audit_failure_rolls_back_role_and_duplicate_grants_are_quiet(app: Application) -> laravel::Result<()> {
    use erp_authorization::contracts::{Role, operator_change};
    let slug = unique_slug();
    provision(&app, &slug).await;
    let record = find_by_slug(&slug.parse().unwrap()).await?.unwrap();
    let result = with_tenant(&record, async {
        erp_organization::contracts::create_company("A", "Alpha", "UTC", "USD").await?;
        for _ in 0..2 {
            operator_change("A", None, 12, Role::Reader, true).await?;
        }
        let tenant = record.id.as_uuid();
        assert_eq!(
            db::query!("SELECT count(*) FROM audit_events WHERE tenant_id={tenant} AND event_type='iam.role.assigned'")
                .scalar::<i64>()
                .await?,
            Some(1)
        );
        db::query!("ALTER TABLE audit_events ADD CONSTRAINT fail_test CHECK(event_type<>'iam.role.unassigned')")
            .statement()
            .await?;
        assert!(operator_change("A", None, 12, Role::Reader, false).await.is_err());
        assert_eq!(
            db::query!("SELECT count(*) FROM iam_role_assignments")
                .scalar::<i64>()
                .await?,
            Some(1)
        );
        assert!(db::query!("DELETE FROM audit_events").delete().await.is_err());
        Ok::<(), laravel::Error>(())
    })
    .await?;
    drop_tenant_database(&slug).await;
    result
}

#[laravel::test]
async fn settings_are_tenant_local_versioned_and_atomic(app: Application) -> laravel::Result<()> {
    use erp_configuration::contracts as cfg;
    use erp_currency::contracts as currency;
    use erp_kernel::{CurrencyCode, Money};
    use erp_localization::contracts as localization;
    let (a, b) = (unique_slug(), unique_slug());
    eprintln!("settings test databases erp_t_{a} erp_t_{b}");
    for slug in [&a, &b] {
        provision(&app, slug).await;
    }
    app.command(&format!("settings:defaults {a} en Asia/Tokyo JPY 0"))
        .await
        .assert_successful();
    app.command(&format!("settings:defaults {a} id UTC USD 0"))
        .await
        .assert_failed();
    app.command(&format!("settings:defaults {a} xx UTC USD 1"))
        .await
        .assert_failed();
    app.command(&format!("settings:defaults {a} en Invalid/Zone USD 1"))
        .await
        .assert_failed();
    app.command(&format!("settings:currency {a} USD --mode half_even --version 0"))
        .await
        .assert_successful();
    app.command(&format!("settings:currency {a} USD --mode other --version 1"))
        .await
        .assert_failed();
    for slug in [&a, &b] {
        app.command(&format!("organization:company {slug} HQ Main"))
            .await
            .assert_successful();
        let record = find_by_slug(&slug.parse().unwrap()).await?.unwrap();
        with_tenant(&record,async {
            let changed=slug==&a;
            let company=erp_organization::contracts::company_id("HQ").await?;
            let details=erp_organization::contracts::companies(&[company]).await?.pop().unwrap();
            assert_eq!(details.currency,if changed{"JPY"}else{"IDR"});
            assert_eq!(details.timezone,if changed{"Asia/Tokyo"}else{"Asia/Jakarta"});
            assert_eq!(cfg::tenant().await?.locale,if changed{"en"}else{"id"});
            assert_eq!(currency::lookup("IDR").await?.minor_units,2);
            assert_eq!(currency::lookup("KWD").await?.minor_units,3);
            let amount=Money::parse("1.005",CurrencyCode::USD).unwrap();
            let rounded=currency::lookup("USD").await?.round(&amount).unwrap();
            assert_eq!(rounded.amount().to_string(),if changed{"1.00"}else{"1.01"});
            assert_eq!(localization::business_date(&details.timezone,16*3600).await?,if changed{"1970-01-02"}else{"1970-01-01"});
            assert_eq!(db::query!("SELECT count(*) FROM audit_events WHERE event_type='cfg.setting.changed' AND company_id IS NULL")
                .scalar::<i64>().await?,Some(if changed{2}else{0}));
            db::query!("ALTER TABLE audit_events ADD CONSTRAINT reject_settings CHECK(event_type<>'cfg.setting.changed') NOT VALID").statement().await?;
            let old=cfg::tenant().await?;
            assert!(cfg::set_tenant(cfg::Defaults{timezone:"UTC".into(),currency:"USD".into(),locale:"en".into(),lock_version:old.lock_version}).await.is_err());
            assert_eq!(cfg::tenant().await?.timezone,old.timezone);
            Ok::<(),laravel::Error>(())
        }).await??;
        drop_tenant_database(slug).await;
    }
    Ok(())
}

/// SEC-19/20. Reuse company and object IDs across tenants and vary only the active scope.
#[laravel::test]
async fn tenant_cache_keys_and_file_paths_fail_closed(app: Application) {
    use erp_tenancy::contracts::{TenancyError, cache_key, file_path};
    let company = uuid::Uuid::now_v7();
    let other = uuid::Uuid::now_v7();
    let object = uuid::Uuid::now_v7();
    let mut scopes = Vec::new();
    for slug in [unique_slug(), unique_slug()] {
        provision(&app, &slug).await;
        let tenant = find_by_slug(&slug.parse().unwrap()).await.unwrap().unwrap();
        let id = tenant.id.as_uuid();
        let keys = with_tenant(&tenant, async {
            let key = cache_key(company, "reports", object).unwrap();
            let path = file_path(company, "reports", object).unwrap();
            assert!(key.starts_with(&format!("tenant:{id}:")));
            assert!(path.starts_with(&format!("tenants/{id}/")));
            assert_ne!(key, cache_key(other, "reports", object).unwrap());
            assert_ne!(path, file_path(other, "reports", object).unwrap());
            for invalid in ["", "..", "../escape", "a/b", r"a\b", "x:y", "%2f"] {
                assert!(matches!(
                    file_path(company, invalid, object),
                    Err(TenancyError::InvalidNamespace)
                ));
                assert!(matches!(
                    cache_key(company, invalid, object),
                    Err(TenancyError::InvalidNamespace)
                ));
            }
            (key, path)
        })
        .await
        .unwrap();
        scopes.push(keys);
        assert!(matches!(
            cache_key(company, "reports", object),
            Err(TenancyError::NoTenant)
        ));
        assert!(matches!(
            file_path(company, "reports", object),
            Err(TenancyError::NoTenant)
        ));
        drop_tenant_database(&slug).await;
    }
    assert_ne!(scopes[0].0, scopes[1].0);
    assert_ne!(scopes[0].1, scopes[1].1);
}

/// M2. Unit definitions are shared by companies in a tenant, never across tenants.
#[laravel::test]
async fn masterdata_units_resolve_only_in_the_active_catalog(app: Application) -> laravel::Result<()> {
    use erp_masterdata::contracts;
    assert!(contracts::units().await.is_err());
    let (a, b) = (unique_slug(), unique_slug());
    eprintln!("unit test databases erp_t_{a} erp_t_{b}");
    for slug in [&a, &b] {
        provision(&app, slug).await;
        app.command(&format!("masterdata:units {slug}"))
            .await
            .assert_successful()
            .assert_output_contains(r#""code":"KG""#);
    }
    for (input, output) in [
        ("1.25 KG G", r#"{"value":"1250","uom":"G"}"#),
        ("1 MM M", r#"{"value":"0.001","uom":"M"}"#),
        ("0.001 L ML", r#"{"value":"1","uom":"ML"}"#),
        ("3 PCS PCS", r#"{"value":"3","uom":"PCS"}"#),
    ] {
        app.command(&format!("masterdata:convert {a} {input}"))
            .await
            .assert_successful()
            .assert_output_contains(output);
    }
    for invalid in [
        "1 KG L",
        "1 BOX BOX",
        "1 kg G",
        "NaN G KG",
        "0.000001 MG KG",
        "1000000000 KG G",
    ] {
        app.command(&format!("masterdata:convert {a} {invalid}"))
            .await
            .assert_failed();
    }
    let tenant = db::connection(&format!("tenant_{a}"))?;
    db::query!(
        tenant,
        "INSERT INTO md_uoms(code,dimension,power10) VALUES ('DM','length',-1)"
    )
    .statement()
    .await?;
    app.command(&format!("masterdata:convert {a} 1 M DM"))
        .await
        .assert_successful()
        .assert_output_contains(r#""value":"10""#);
    app.command(&format!("masterdata:convert {b} 1 M DM"))
        .await
        .assert_failed();
    drop_tenant_database(&a).await;
    drop_tenant_database(&b).await;
    Ok(())
}

#[laravel::test]
async fn item_registration_is_scoped_replayable_and_atomic(app: Application) -> laravel::Result<()> {
    let (a, b) = (unique_slug(), unique_slug());
    eprintln!("item test databases erp_t_{a} erp_t_{b}");
    for slug in [&a, &b] {
        provision(&app, slug).await;
        app.command(&format!("organization:company {slug} HQ Main"))
            .await
            .assert_successful();
    }
    app.command(&format!("organization:company {a} BR Branch"))
        .await
        .assert_successful();
    let key = uuid::Uuid::now_v7();
    let other = uuid::Uuid::now_v7();
    let create = format!("masterdata:create-item {a} HQ SKU_1 Coffee KG {key}");
    for _ in 0..2 {
        app.command(&create).await.assert_successful();
    }
    for invalid in [
        format!("HQ SKU_1 Coffee G {key}"),
        format!("HQ SKU_1 Coffee KG {other}"),
        format!("HQ SKU_2 Tea KG {key}"),
        format!("HQ SKU_2 Tea BOX {other}"),
        format!("HQ bad! Tea PCS {other}"),
    ] {
        app.command(&format!("masterdata:create-item {a} {invalid}"))
            .await
            .assert_failed();
    }
    app.command(&format!("masterdata:item {a} HQ SKU_1"))
        .await
        .assert_successful()
        .assert_output_contains("Coffee");
    for scope in [format!("{a} BR"), format!("{b} HQ")] {
        app.command(&format!("masterdata:item {scope} SKU_1"))
            .await
            .assert_failed();
        app.command(&format!("masterdata:create-item {scope} SKU_1 Bottle PCS {key}"))
            .await
            .assert_successful();
        app.command(&format!("masterdata:item {scope} SKU_1"))
            .await
            .assert_successful()
            .assert_output_contains("Bottle");
    }
    let conn = db::connection(&format!("tenant_{a}"))?;
    db::query!(
        conn,
        "ALTER TABLE int_outbox_events ADD CONSTRAINT reject_items CHECK (event_type<>'md.item.created') NOT VALID"
    )
    .statement()
    .await?;
    app.command(&format!("masterdata:create-item {a} HQ SKU_2 Tea KG {other}"))
        .await
        .assert_failed();
    app.command(&format!("masterdata:item {a} HQ SKU_2"))
        .await
        .assert_failed();
    for (slug, count) in [(&a, 2_i64), (&b, 1)] {
        let conn = db::connection(&format!("tenant_{slug}"))?;
        let tenant = find_by_slug(&slug.parse().unwrap()).await?.unwrap().id.as_uuid();
        assert_eq!(
            db::query!(conn, "SELECT count(*) FROM md_items")
                .scalar::<i64>()
                .await?,
            Some(count)
        );
        assert_eq!(
            db::query!(
                conn,
                "SELECT count(*) FROM audit_events WHERE event_type='md.item.created'"
            )
            .scalar::<i64>()
            .await?,
            Some(count)
        );
        assert_eq!(
            db::query!(conn, "SELECT count(*) FROM int_outbox_events")
                .scalar::<i64>()
                .await?,
            Some(count)
        );
        assert_eq!(
            db::query!(
                conn,
                "SELECT count(*) FROM int_outbox_events e
            JOIN md_items i ON e.company_id=i.company_id AND e.payload->>'item_id'=i.id::text
            JOIN md_uoms u ON u.id=i.base_uom_id AND e.payload->>'base_uom'=u.code
            JOIN audit_events a ON a.subject_id=i.id::text AND a.correlation_id=e.correlation_id
              AND a.company_id=i.company_id AND a.tenant_id=e.tenant_id AND a.event_type=e.event_type
            WHERE e.schema_version=1 AND e.event_type='md.item.created' AND e.tenant_id={tenant}
              AND e.payload->>'code'=i.code AND e.payload->>'name'=i.name"
            )
            .scalar::<i64>()
            .await?,
            Some(count)
        );
        drop_tenant_database(slug).await;
    }
    Ok(())
}

#[laravel::test]
async fn business_partners_are_scoped_replayable_and_atomic(app: Application) -> laravel::Result<()> {
    let (a, b) = (unique_slug(), unique_slug());
    eprintln!("partner test databases erp_t_{a} erp_t_{b}");
    for slug in [&a, &b] {
        provision(&app, slug).await;
        app.command(&format!("organization:company {slug} HQ Main"))
            .await
            .assert_successful();
    }
    app.command(&format!("organization:company {a} BR Branch"))
        .await
        .assert_successful();
    let key = uuid::Uuid::now_v7();
    let create = format!("masterdata:create-partner {a} HQ tests/fixtures/partner.json {key}");
    app.command(&create).await.assert_successful();
    let conn = db::connection(&format!("tenant_{a}"))?;
    let id = db::query!(conn, "SELECT id FROM md_partners")
        .scalar::<uuid::Uuid>()
        .await?
        .unwrap();
    app.command(&create)
        .await
        .assert_successful()
        .assert_output_contains(&id.to_string());
    app.command(&create.replace("partner.json", "supplier.json"))
        .await
        .assert_failed();
    app.command(&create.replace(&key.to_string(), &uuid::Uuid::now_v7().to_string()))
        .await
        .assert_failed();
    app.command(&format!("masterdata:partner {a} HQ BP01"))
        .await
        .assert_successful()
        .assert_output_contains(r#""customer":{"net_days":30}"#)
        .assert_output_contains(r#""supplier":{"net_days":0}"#)
        .assert_output_contains("Bandung")
        .assert_output_contains("Jakarta")
        .assert_output_contains(r#""postal_code":"00123""#);
    for scope in [format!("{a} BR"), format!("{b} HQ")] {
        app.command(&format!("masterdata:partner {scope} BP01"))
            .await
            .assert_failed();
        app.command(&format!(
            "masterdata:create-partner {scope} tests/fixtures/supplier.json {key}"
        ))
        .await
        .assert_successful();
        app.command(&format!("masterdata:partner {scope} BP01"))
            .await
            .assert_successful()
            .assert_output_contains("Pemasok Contoh")
            .assert_output_contains(r#""customer":null"#)
            .assert_output_contains(r#""billing":null"#)
            .assert_output_missing("Bandung");
    }
    let error = db::query!(
        conn,
        "INSERT INTO md_partner_addresses(company_id,partner_id,kind,street,city,country)
        SELECT c.id,p.id,'billing','Street','City','ID' FROM org_companies c CROSS JOIN md_partners p
        WHERE c.code='HQ' AND p.name='Pemasok Contoh'"
    )
    .statement()
    .await
    .unwrap_err();
    assert!(
        error.to_string().contains("fk_md_partner_addresses__partner"),
        "{error}"
    );
    app.command(&format!("organization:company {a} TX Rollback"))
        .await
        .assert_successful();
    db::query!(
        conn,
        "ALTER TABLE int_outbox_events ADD CONSTRAINT reject_partner CHECK(event_type<>'md.partner.created') NOT VALID"
    )
    .statement()
    .await?;
    app.command(&create.replace(" HQ ", " TX ")).await.assert_failed();
    app.command(&format!("masterdata:partner {a} TX BP01"))
        .await
        .assert_failed();
    assert_eq!(
        db::query!(conn, "SELECT count(*) FROM md_partners")
            .scalar::<i64>()
            .await?,
        Some(2)
    );
    assert_eq!(
        db::query!(conn, "SELECT count(*) FROM md_partner_addresses")
            .scalar::<i64>()
            .await?,
        Some(2)
    );
    assert_eq!(
        db::query!(
            conn,
            "SELECT count(*) FROM audit_events WHERE event_type='md.partner.created'"
        )
        .scalar::<i64>()
        .await?,
        Some(2)
    );
    assert_eq!(
        db::query!(conn, "SELECT count(*) FROM int_outbox_events")
            .scalar::<i64>()
            .await?,
        Some(2)
    );
    assert_eq!(
        db::query!(
            conn,
            "SELECT count(*) FROM int_outbox_events e
        JOIN md_partners p ON e.company_id=p.company_id AND e.payload->>'partner_id'=p.id::text
        JOIN audit_events a ON a.subject_id=p.id::text AND a.correlation_id=e.correlation_id
          AND a.company_id=p.company_id AND a.tenant_id=e.tenant_id AND a.event_type=e.event_type
        WHERE e.schema_version=1 AND e.event_type='md.partner.created'
          AND a.after_state=jsonb_build_object('customer_days',p.customer_days,'supplier_days',p.supplier_days)
          AND e.payload=a.after_state || jsonb_build_object('partner_id',p.id,'lock_version',0)"
        )
        .scalar::<i64>()
        .await?,
        Some(2)
    );
    drop_tenant_database(&a).await;
    drop_tenant_database(&b).await;
    Ok(())
}

#[laravel::test]
async fn numbering_scopes_retries_and_concurrent_reservations(app: Application) -> laravel::Result<()> {
    use erp_numbering::contracts::Series;
    use uuid::Uuid;
    let (a, b) = (unique_slug(), unique_slug());
    eprintln!("numbering test databases erp_t_{a} erp_t_{b}");
    for slug in [&a, &b] {
        provision(&app, slug).await;
        app.command(&format!("organization:company {slug} AC Main"))
            .await
            .assert_successful();
        app.command(&format!("numbering:series {slug} AC SO 2026-12 fast"))
            .await
            .assert_successful();
    }
    for command in [
        "organization:company TEN BR Branch",
        "organization:unit TEN AC JKT Jakarta site",
        "organization:unit TEN AC WH Warehouse warehouse",
        "numbering:series TEN AC SO 2026-12 fast",
        "numbering:series TEN AC SO 2026-12 fast --site JKT",
        "numbering:series TEN BR SO 2026-12 fast",
        "numbering:series TEN AC PO 2026-12 fast",
        "numbering:series TEN AC SO 2027-01 fast",
    ] {
        app.command(&command.replace("TEN", &a)).await.assert_successful();
    }
    for args in [
        "AC SO 2026-12 gapless",
        "BR SO 2026-12 fast --site JKT",
        "AC SO 2026-12 fast --site WH",
        "AC SO 2026-13 fast",
        "AC SO 2026-01 unknown",
        "AC bad 2026-01 fast",
    ] {
        app.command(&format!("numbering:series {a} {args}"))
            .await
            .assert_failed();
    }
    let doc = Uuid::now_v7();
    for _ in 0..2 {
        app.command(&format!("numbering:reserve {a} AC SO 2026-12 {doc}"))
            .await
            .assert_successful()
            .assert_output_contains("SO/AC/202612/000001");
    }
    app.command(&format!("numbering:lookup {a} AC {doc}"))
        .await
        .assert_successful()
        .assert_output_contains("SO/AC/202612/000001");
    for (slug, company) in [(&a, "BR"), (&b, "AC")] {
        app.command(&format!("numbering:lookup {slug} {company} {doc}"))
            .await
            .assert_failed();
        app.command(&format!("numbering:reserve {slug} {company} SO 2026-12 {doc}"))
            .await
            .assert_successful()
            .assert_output_contains(&format!("SO/{company}/202612/000001"));
    }
    for (kind, period, site, prefix) in [
        ("PO", "2026-12", "", "PO/AC/202612"),
        ("SO", "2027-01", "", "SO/AC/202701"),
        ("SO", "2026-12", " --site JKT", "SO/AC/JKT/202612"),
    ] {
        let base = format!("numbering:reserve {a} AC {kind} {period}");
        app.command(&format!("{base} {doc}{site}")).await.assert_failed();
        app.command(&format!("{base} {}{site}", Uuid::now_v7()))
            .await
            .assert_successful()
            .assert_output_contains(&format!("{prefix}/000001"));
    }
    let tenant = find_by_slug(&a.parse().unwrap()).await?.unwrap();
    assert!(Series::resolve("AC", None, "SO", "2026-12").await.is_err());
    let series = with_tenant(&tenant, Series::resolve("AC", None, "SO", "2026-12")).await??;
    let other = find_by_slug(&b.parse().unwrap()).await?.unwrap();
    assert!(
        with_tenant(&other, Box::pin(app::numbering::reserve(&series, Uuid::now_v7())))
            .await?
            .is_err()
    );
    async fn check_reservations(series: Series) -> laravel::Result<()> {
        db::transaction(async |_tx| {
            assert!(
                Box::pin(app::numbering::reserve(&series, Uuid::now_v7()))
                    .await
                    .is_err()
            );
            Ok(())
        })
        .await?;
        let first = Uuid::now_v7();
        let (left, right) = tokio::join!(
            Box::pin(app::numbering::reserve(&series, first)),
            Box::pin(app::numbering::reserve(&series, first))
        );
        let left = left?;
        assert_eq!(left, right?);
        assert_eq!(left.number, "SO/AC/202612/000002");
        let (left, right) = tokio::join!(
            Box::pin(app::numbering::reserve(&series, Uuid::now_v7())),
            Box::pin(app::numbering::reserve(&series, Uuid::now_v7()))
        );
        let mut numbers = [left?.number, right?.number];
        numbers.sort();
        assert_eq!(numbers, ["SO/AC/202612/000003", "SO/AC/202612/000004"]);
        for event in ["num.series.created", "num.number.assigned"] {
            let count = if event == "num.series.created" { 5 } else { 8 };
            assert_eq!(
                db::query!("SELECT count(*) FROM audit_events WHERE event_type={event}")
                    .scalar::<i64>()
                    .await?,
                Some(count)
            );
            assert_eq!(
                db::query!("SELECT count(*) FROM int_outbox_events WHERE event_type={event}")
                    .scalar::<i64>()
                    .await?,
                Some(count)
            );
        }
        Ok::<(), laravel::Error>(())
    }
    with_tenant(&tenant, Box::pin(check_reservations(series))).await??;
    drop_tenant_database(&a).await;
    drop_tenant_database(&b).await;
    Ok(())
}

#[laravel::test]
async fn numbering_gapless_rolls_back_with_document_and_outbox(app: Application) -> laravel::Result<()> {
    use erp_numbering::contracts::{Series, lookup};
    use uuid::Uuid;
    let slug = unique_slug();
    eprintln!("gapless test database erp_t_{slug}");
    provision(&app, &slug).await;
    app.command(&format!("organization:company {slug} AC Main"))
        .await
        .assert_successful();
    app.command(&format!("numbering:series {slug} AC INV 2027-01 gapless"))
        .await
        .assert_successful();
    let tenant = find_by_slug(&slug.parse().unwrap()).await?.unwrap();
    async fn verify_posting() -> laravel::Result<()> {
        let series = Series::resolve("AC", None, "INV", "2027-01").await?;
        let failed = Uuid::now_v7();
        assert!(app::numbering::reserve(&series, failed).await.is_err());
        let rollback = db::transaction(async |tx| {
            let n = app::numbering::gapless(tx, &series, failed).await?;
            assert_eq!(n.number, "INV/AC/202701/000001");
            Err::<(), _>(laravel::Error::msg("test.posting_failed"))
        })
        .await;
        assert!(rollback.is_err());
        assert!(lookup(series.company(), failed).await?.is_none());
        let document = Uuid::now_v7();
        for _ in 0..2 {
            let n = db::transaction(async |tx| app::numbering::gapless(tx, &series, document).await).await?;
            assert_eq!(n.number, "INV/AC/202701/000001");
        }
        db::query!("ALTER TABLE int_outbox_events ADD CONSTRAINT reject_number CHECK(event_type<>'num.number.assigned') NOT VALID").statement().await?;
        assert!(
            db::transaction(async |tx| app::numbering::gapless(tx, &series, failed).await)
                .await
                .is_err()
        );
        assert!(lookup(series.company(), failed).await?.is_none());
        assert_eq!(
            db::query!("SELECT last_value FROM num_series").scalar::<i64>().await?,
            Some(1)
        );
        assert_eq!(
            db::query!("SELECT count(*) FROM audit_events WHERE event_type='num.number.assigned'")
                .scalar::<i64>()
                .await?,
            Some(1)
        );
        assert_eq!(
            db::query!("SELECT count(*) FROM int_outbox_events WHERE event_type='num.number.assigned'")
                .scalar::<i64>()
                .await?,
            Some(1)
        );
        assert!(db::query!("DELETE FROM num_assignments").statement().await.is_err());
        assert!(
            db::query!("UPDATE num_series SET mode='fast'")
                .statement()
                .await
                .is_err()
        );
        Ok(())
    }
    let result = with_tenant(&tenant, verify_posting()).await?;
    drop_tenant_database(&slug).await;
    result
}

fn document_app() -> Application {
    app::testing::configure()
        .with_envs([(
            "DOCUMENTS_CLAMD_SOCKET",
            format!("/tmp/erp-{}.sock", uuid::Uuid::now_v7()),
        )])
        .create()
}

// SEC-24..27. Exercise multipart parsing, private disk and the ClamD wire protocol.
async fn document_journey(
    app: &Application,
    slug: &str,
    email: &str,
    company: &str,
    chosen: &laravel::testing::TestResponse,
) -> laravel::Result<String> {
    use laravel::http::client::Attachment;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let host = format!("{slug}.localhost");
    let _disk = laravel::storage::fake("local")?;
    let socket = laravel::config()
        .section::<app::config::services::Documents>()
        .clamd_socket
        .clone()
        .expect("scan socket configured");
    let listener = tokio::net::UnixListener::bind(&socket)?;
    let key = uuid::Uuid::now_v7().to_string();
    let post = |file: Attachment| {
        app.post("/workspace/documents")
            .header("host", &host)
            .header("accept", "application/json")
            .with_cookies_from(chosen)
            .attach("file", file)
            .form([("company", company), ("key", key.as_str())])
    };
    let pdf = b"%PDF-1.7\n%%EOF";
    let upload = || post(Attachment::from_data(pdf.to_vec(), "report.pdf"));
    upload().await.assert_status(403);
    app.command(&format!("organization:access {slug} A {email} grant --role archivist"))
        .await
        .assert_successful();
    post(Attachment::from_data(b"<svg/>".to_vec(), "evil.pdf"))
        .await
        .assert_status(422);
    post(Attachment::fake("large.pdf", 5300)).await.assert_status(422);
    let scan = async |reply: &[u8]| {
        let (mut conn, _) = listener.accept().await.expect("scanner connection");
        let mut header = [0; 10];
        conn.read_exact(&mut header).await.expect("INSTREAM header");
        assert_eq!(&header, b"zINSTREAM\0");
        assert_eq!(conn.read_u32().await.expect("chunk length") as usize, pdf.len());
        let mut buf = vec![0; pdf.len()];
        conn.read_exact(&mut buf).await.expect("chunk bytes");
        assert_eq!(buf, pdf);
        assert_eq!(conn.read_u32().await.expect("terminating chunk"), 0);
        conn.write_all(reply).await.expect("scan result");
    };
    let submit = async |reply: &[u8]| {
        let (response, ()) = tokio::join!(upload(), scan(reply));
        response
    };
    let checked = async {
        submit(b"stream: test FOUND\0").await.assert_status(422);
        let response = submit(b"stream: OK\0").await;
        response.assert_ok();
        let id = response.json()["id"].as_str().expect("attachment UUID").to_owned();
        submit(b"stream: OK\0").await.assert_json_path("id", &id);
        let (conflict, ()) = tokio::join!(
            post(Attachment::from_data(pdf.to_vec(), "renamed.pdf")),
            scan(b"stream: OK\0")
        );
        conflict.assert_status(409);
        id
    };
    let id = tokio::time::timeout(std::time::Duration::from_secs(15), checked)
        .await
        .expect("scan completed");
    drop(listener);
    std::fs::remove_file(socket)?;
    upload().await.assert_status(503);
    let url = format!("/workspace/documents/download?id={id}");
    app.get("/workspace/documents")
        .header("host", &host)
        .with_cookies_from(chosen)
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_missing_path("0.storage_key");
    let response = app.get(&url).header("host", &host).with_cookies_from(chosen).await;
    response
        .assert_ok()
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("content-type", "application/octet-stream");
    assert!(
        response
            .header("content-disposition")
            .expect("download disposition")
            .starts_with("attachment")
    );
    assert_eq!(response.bytes().as_ref(), pdf.as_slice());
    let conn = db::connection(&format!("tenant_{slug}"))?;
    assert_eq!(
        db::query!(
            conn,
            "SELECT count(*) FROM int_outbox_events WHERE event_type='doc.attachment.created'"
        )
        .scalar::<i64>()
        .await?,
        Some(1)
    );
    Box::pin(notification_journey(app, slug, company, chosen, &id)).await?;
    let path = db::query!(conn, "SELECT storage_key FROM doc_attachments")
        .scalar::<String>()
        .await?
        .expect("stored key");
    assert!(path.contains(&format!("/companies/{company}/attachments/")));
    laravel::storage::disk("local")?.put(&path, "corrupt").await?;
    app.get(&url)
        .header("host", &host)
        .with_cookies_from(chosen)
        .await
        .assert_status(500);
    app.command(&format!("organization:access {slug} A {email} revoke --role archivist"))
        .await
        .assert_successful();
    app.get(&url)
        .header("host", &host)
        .with_cookies_from(chosen)
        .await
        .assert_status(403);
    app.get("/workspace/notifications")
        .header("host", &host)
        .with_cookies_from(chosen)
        .await
        .assert_status(403);
    Ok(id)
}

async fn notification_journey(
    app: &Application,
    slug: &str,
    company: &str,
    chosen: &laravel::testing::TestResponse,
    id: &str,
) -> laravel::Result<()> {
    let host = format!("{slug}.localhost");
    let conn = db::connection(&format!("tenant_{slug}"))?;
    let inbox = || {
        app.get("/workspace/notifications")
            .header("host", &host)
            .with_cookies_from(chosen)
    };
    let response = inbox().await;
    let page = response.assert_inertia();
    page.has_count("messages", 1)
        .equals("messages.0.locale", "en")
        .equals("messages.0.resource_id", id)
        .equals("messages.0.read", false);
    let message = page.page().props["messages"][0]["id"].as_str().expect("message id");
    let read = |company: &str, id: &str| {
        app.post("/workspace/notifications/read")
            .header("host", &host)
            .with_cookies_from(chosen)
            .form([("company", company), ("id", id)])
    };
    read(id, message).await.assert_status(403);
    read(company, id).await.assert_status(404);
    for _ in 0..2 {
        read(company, message)
            .await
            .assert_redirect_to("/workspace/notifications");
    }
    let change = |enabled: &str, locale: &str, version: &str| {
        app.post("/workspace/notifications/preferences")
            .header("host", &host)
            .with_cookies_from(chosen)
            .form([
                ("company", company),
                ("enabled", enabled),
                ("locale", locale),
                ("lock_version", version),
            ])
    };
    change("off", "xx", "0").await.assert_status(422);
    change("off", "inherit", "0")
        .await
        .assert_redirect_to("/workspace/notifications");
    change("on", "en", "0").await.assert_status(409);
    app.command(&format!("documents:hold {slug} A {id} enable 0"))
        .await
        .assert_successful();
    app.command(&format!("documents:hold {slug} A {id} disable 0"))
        .await
        .assert_failed();
    app.command(&format!("organization:company {slug} OTHER Other"))
        .await
        .assert_successful();
    app.command(&format!("documents:hold {slug} OTHER {id} disable 1"))
        .await
        .assert_failed();
    let record = find_by_slug(&slug.parse().expect("test slug"))
        .await?
        .expect("tenant record");
    with_tenant(&record, async {
        let other = erp_organization::contracts::company_id("OTHER").await?;
        assert!(
            erp_documents::contracts::AttachmentStore::find(other, id.parse().expect("uuid"))
                .await
                .is_err()
        );
        assert!(erp_documents::contracts::list(other, None).await?.is_empty());
        Ok::<(), laravel::Error>(())
    })
    .await??;
    let retained = db::query!(conn, "DELETE FROM doc_attachments WHERE id={id}::text::uuid")
        .statement()
        .await
        .expect_err("active hold blocks deletion");
    assert!(retained.to_string().contains("documents.retained"));
    change("on", "id", "1")
        .await
        .assert_redirect_to("/workspace/notifications");
    app.command(&format!("documents:hold {slug} A {id} disable 1"))
        .await
        .assert_successful();

    inbox()
        .await
        .assert_inertia()
        .has_count("messages", 2)
        .equals("messages.0.message", "Penahanan dokumen telah dicabut.")
        .equals("messages.1.read", true)
        .equals("messages.1.locale", "en")
        .equals("preferences.lock_version", 2);
    assert_eq!(
        db::query!(
            conn,
            "SELECT count(*) FROM ntf_deliveries WHERE status='suppressed' AND template='document.held'"
        )
        .scalar::<i64>()
        .await?,
        Some(1)
    );
    assert_eq!(
        db::query!(
            conn,
            "SELECT count(*) FROM int_outbox_events WHERE event_type='ntf.preference.changed'"
        )
        .scalar::<i64>()
        .await?,
        Some(2)
    );
    assert_eq!(
        db::query!(
            conn,
            "SELECT count(*) FROM audit_events WHERE event_type='ntf.preference.changed'"
        )
        .scalar::<i64>()
        .await?,
        Some(2)
    );
    Ok(())
}

#[laravel::test]
async fn notification_delivery_is_atomic_scoped_and_concurrent(app: Application) -> laravel::Result<()> {
    use erp_notification::contracts::{Inbox, Notice, Notifier, Preferences};
    use erp_organization::contracts as org;
    use uuid::Uuid;
    let slug = unique_slug();
    provision(&app, &slug).await;
    let record = find_by_slug(&slug.parse().expect("slug")).await?.expect("tenant");
    let result = with_tenant(&record, async {
        org::create_company("A", "Alpha", "UTC", "USD").await?;
        org::create_company("B", "Beta", "UTC", "USD").await?;
        let inbox = Inbox {
            company: org::company_id("A").await?,
            user: 42,
        };
        let event = Uuid::now_v7();
        let resource = Uuid::now_v7();
        let rollback = db::transaction(async |tx| {
            Notifier::deliver(tx, inbox, event, resource, Notice::Held, "en").await?;
            Err::<(), _>(laravel::abort(409))
        })
        .await;
        assert!(rollback.is_err());
        assert!(inbox.list(None).await?.is_empty());
        let deliver = async || {
            db::transaction(async |tx| Notifier::deliver(tx, inbox, event, resource, Notice::Held, "en").await).await
        };
        let (a, b) = tokio::join!(Box::pin(deliver()), Box::pin(deliver()));
        let id = a?;
        assert_eq!(id, b?);
        assert_eq!(inbox.list(None).await?.len(), 1);
        assert!(inbox.list(Some(id)).await?.is_empty());
        assert!(
            db::transaction(async |tx| { Notifier::deliver(tx, inbox, event, resource, Notice::Released, "en").await })
                .await
                .is_err()
        );
        for other in [
            Inbox { user: 43, ..inbox },
            Inbox {
                company: org::company_id("B").await?,
                ..inbox
            },
        ] {
            assert!(other.list(None).await?.is_empty());
            assert!(db::transaction(async |tx| other.mark_read(tx, id).await).await.is_err());
        }
        let muted = db::transaction(async |tx| {
            inbox
                .change(
                    tx,
                    &Preferences {
                        enabled: false,
                        locale: None,
                        lock_version: 0,
                    },
                )
                .await?;
            Notifier::deliver(tx, inbox, Uuid::now_v7(), resource, Notice::Uploaded, "id").await
        })
        .await?;
        assert!(
            db::transaction(async |tx| inbox.mark_read(tx, muted).await)
                .await
                .is_err()
        );
        assert_eq!(inbox.list(None).await?.len(), 1);
        Ok::<(), laravel::Error>(())
    })
    .await?;
    drop_tenant_database(&slug).await;
    result
}

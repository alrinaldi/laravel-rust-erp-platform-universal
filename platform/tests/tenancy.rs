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
    expected: String,
}

#[job]
impl WhoAmI {
    fn middleware(&self) -> impl IntoMiddleware {
        tenant_scope
    }

    async fn handle(self) -> laravel::Result<()> {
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

    let inside = with_tenant(&record, async { WhoAmI { expected: slug.clone() }.dispatch().await })
        .await
        .unwrap();
    assert!(inside.is_ok(), "job inside the tenant scope: {inside:?}");

    assert!(
        erp_tenancy::contracts::current_tenant().is_none(),
        "with_tenant must restore the context"
    );
    let outside = WhoAmI { expected: slug.clone() }.dispatch().await;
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
    app.get("/workspace/home")
        .header("host", &host)
        .with_cookies_from(&chosen)
        .await
        .assert_inertia()
        .has_count("companies", 1)
        .equals("current", &ac)
        .has_count("units", 2)
        .equals("units.0.name", "Jakarta")
        .equals("units.1.depth", 1);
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
        .with_cookies_from(&workspace)
        .await
        .assert_status(403);
    app.get("/auth/tenants")
        .with_cookies_from(&workspace)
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

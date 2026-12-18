// SPDX-License-Identifier: AGPL-3.0-or-later
//! Database-layer spike for ADR-015 / ADR-008: exercises laravel-rust-database 0.4.0 directly
//! against PostgreSQL. Each check prints PASS/FAIL; the process exits non-zero on any FAIL.

use laravel::config::database::{ConnectionConfig, Database};
use laravel::db::DatabaseManager;
use std::str::FromStr;

type R<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

struct Report { failures: u32 }
impl Report {
    fn check(&mut self, id: &str, ok: bool, detail: impl AsRef<str>) {
        println!("{} {id}: {}", if ok { "PASS" } else { "FAIL" }, detail.as_ref());
        if !ok { self.failures += 1; }
    }
}

fn url(db: &str) -> String {
    let base = std::env::var("PG_BASE").unwrap_or_else(|_| "postgres://postgres:secret@127.0.0.1:5432".into());
    format!("{base}/{db}")
}

#[tokio::main]
async fn main() -> R<()> {
    let mut rep = Report { failures: 0 };

    // App default points at a connection that is never registered: code that escapes a tenant
    // scope must fail closed instead of silently using another database.
    let mut cfg = Database::default();
    cfg.default = "no_tenant_selected".into();
    let db = std::sync::Arc::new(DatabaseManager::new(&cfg, std::env::temp_dir()));
    db.add_connection("landlord", ConnectionConfig::new(url("erp_landlord")));
    db.add_connection("tenant_alpha", ConnectionConfig::new(url("erp_t_alpha")));
    db.add_connection("tenant_beta", ConnectionConfig::new(url("erp_t_beta")));

    // ---------- schema per tenant (raw SQL, as tenant migrations would) ----------
    for t in ["tenant_alpha", "tenant_beta"] {
        let c = db.connection(t)?;
        for sql in [
            "drop table if exists spike_invoices",
            "drop role if exists spike_app",
            "create table spike_invoices (
                id uuid primary key,
                company_id uuid not null,
                number text not null,
                amount numeric(19,4) not null,
                currency_code char(3) not null,
                status text not null check (status in ('draft','posted')),
                note text,
                unique (company_id, id))",
            "create or replace function spike_block_posted() returns trigger language plpgsql as $$
             begin
               if old.status = 'posted' and (new.amount is distinct from old.amount
                   or new.currency_code is distinct from old.currency_code
                   or new.number is distinct from old.number) then
                 raise exception 'posted document is immutable' using errcode = 'P0001';
               end if;
               return new;
             end $$",
            "create trigger trg_spike_invoices__block_update_when_posted before update on spike_invoices
               for each row execute function spike_block_posted()",
        ] {
            c.query(sql).statement().await?;
        }
    }

    // ---------- S2: UUIDv7 ids ----------
    let id = uuid::Uuid::now_v7();
    rep.check("S2 uuidv7", id.get_version_num() == 7, format!("generated {id}"));

    // ---------- S1: exact decimals ----------
    let alpha = db.connection("tenant_alpha")?;
    let company = uuid::Uuid::now_v7();
    let samples = ["1234567890.1234", "0.0001", "-999999999999999.9999", "0.1"];
    for (i, s) in samples.iter().enumerate() {
        let amount = laravel::numeric::Decimal::from_str(s)?;
        alpha.query("insert into spike_invoices (id, company_id, number, amount, currency_code, status) values ($1,$2,$3,$4,'IDR','draft')")
            .bind(uuid::Uuid::now_v7()).bind(company).bind(format!("A-{i}")).bind(amount)
            .statement().await?;
    }
    let rows = alpha.query("select amount from spike_invoices order by number").select().await?;
    let back: Vec<String> = rows.iter().map(|r| r.try_get::<laravel::numeric::Decimal>(0).map(|d| d.to_string())).collect::<Result<_, _>>()?;
    let expected: Vec<String> = ["1234567890.1234", "0.0001", "-999999999999999.9999", "0.1000"].iter().map(|s| s.to_string()).collect();
    let exact = back.iter().zip(expected.iter()).all(|(b, e)| laravel::numeric::Decimal::from_str(b).ok() == laravel::numeric::Decimal::from_str(e).ok());
    rep.check("S1 decimal round-trip", exact, format!("read back {back:?}"));
    let d = laravel::numeric::Decimal::from_str("1234567890.1234")?;
    let json = serde_json::to_string(&d)?;
    rep.check("S1 decimal serializes as JSON string", json.starts_with('"'), format!("serde_json -> {json}"));
    let sum = alpha.query("select sum(amount) from spike_invoices").select().await?;
    let total = sum[0].try_get::<laravel::numeric::Decimal>(0)?;
    rep.check("S1 exact SUM in database", total == laravel::numeric::Decimal::from_str("-999998765432109.7764")?, format!("sum = {total}"));

    // ---------- S3: two tenant databases, task-scoped default connection ----------
    let beta = db.connection("tenant_beta")?;
    beta.query("insert into spike_invoices (id, company_id, number, amount, currency_code, status) values ($1,$2,'B-0',1,'IDR','draft')")
        .bind(uuid::Uuid::now_v7()).bind(company).statement().await?;
    let count_in = |name: &'static str| {
        let db = db.clone();
        async move {
            db.using_connection(name, async {
                let mut seen = Vec::new();
                for _ in 0..50 {
                    let rows = db.default_connection()?.query("select number from spike_invoices").select().await?;
                    for r in rows { seen.push(r.try_get::<String>(0)?); }
                    tokio::task::yield_now().await;
                }
                R::Ok(seen)
            }).await
        }
    };
    let (a, b) = tokio::join!(count_in("tenant_alpha"), count_in("tenant_beta"));
    let (a, b) = (a?, b?);
    let a_ok = !a.is_empty() && a.iter().all(|n| n.starts_with("A-"));
    let b_ok = !b.is_empty() && b.iter().all(|n| n.starts_with("B-"));
    rep.check("S3 concurrent scoped tenants never mix", a_ok && b_ok, format!("alpha rows {} (all A-*: {a_ok}), beta rows {} (all B-*: {b_ok})", a.len(), b.len()));

    // Outside any scope the default must not resolve to a tenant.
    let outside = db.default_connection().and_then(|c| Ok(c));
    let outside_ok = match outside {
        Err(_) => true,
        Ok(c) => c.query("select 1").select().await.is_err(),
    };
    rep.check("S3 no scope -> fails closed", outside_ok, "default connection outside a tenant scope errors");

    // ---------- S4 (partial): task-local scope and spawned tasks ----------
    // Inside a tenant scope, (a) awaited work inherits the scope, (b) a spawned task does NOT.
    let db2 = db.clone();
    let (inherited, spawned) = db.using_connection("tenant_beta", async {
        let inherited = db.default_connection_name();
        let spawned = tokio::spawn(async move { db2.default_connection_name() }).await.unwrap_or_default();
        (inherited, spawned)
    }).await;
    rep.check("S4 awaited work inherits tenant scope", inherited == "tenant_beta", format!("inside scope: {inherited}"));
    rep.check("S4 spawned task falls back to app default (fail-closed name)", spawned == "no_tenant_selected", format!("tokio::spawn sees: {spawned} -> background work must carry tenant id and re-enter using_connection"));
    // Re-entering the scope explicitly in the spawned task works:
    let db3 = db.clone();
    let reentered = tokio::spawn(async move {
        db3.using_connection("tenant_beta", async { db3.default_connection_name() }).await
    }).await.unwrap_or_default();
    rep.check("S4 explicit re-entry in spawned task", reentered == "tenant_beta", format!("re-entered: {reentered}"));

    // ---------- S7: transaction rollback ----------
    let before = alpha.query("select count(*)::bigint from spike_invoices").select().await?[0].try_get::<i64>(0)?;
    let res: laravel::Result<()> = alpha.transaction(async |tx| {
        tx.query("insert into spike_invoices (id, company_id, number, amount, currency_code, status) values ($1,$2,'A-TX',5,'IDR','draft')")
            .bind(uuid::Uuid::now_v7()).bind(company).statement().await?;
        Err(laravel::error::fail("simulated failure after first insert"))
    }).await;
    let after = alpha.query("select count(*)::bigint from spike_invoices").select().await?[0].try_get::<i64>(0)?;
    rep.check("S7 transaction rollback", res.is_err() && before == after, format!("rows before {before}, after {after}"));

    // ---------- S7: posted rows immutable (trigger) ----------
    alpha.query("update spike_invoices set status = 'posted' where number = 'A-0'").statement().await?;
    let blocked = alpha.query("update spike_invoices set amount = 1 where number = 'A-0'").statement().await;
    let note_ok = alpha.query("update spike_invoices set note = 'allowed' where number = 'A-0'").statement().await;
    rep.check("S7 posted row amount update blocked", blocked.is_err(), format!("{:?}", blocked.err().map(|e| e.to_string())));
    rep.check("S7 non-financial column still editable", note_ok.is_ok(), "note update allowed");

    // ---------- S7: insert-only grants for the app role ----------
    for sql in [
        "create role spike_app login password 'app'",
        "grant select, insert on spike_invoices to spike_app",
    ] { alpha.query(sql).statement().await?; }
    db.add_connection("tenant_alpha_app", ConnectionConfig::new(url("erp_t_alpha").replace("postgres:secret", "spike_app:app")));
    let app = db.connection("tenant_alpha_app")?;
    let ins = app.query("insert into spike_invoices (id, company_id, number, amount, currency_code, status) values ($1,$2,'A-APP',2,'IDR','draft')")
        .bind(uuid::Uuid::now_v7()).bind(company).statement().await;
    let upd = app.query("update spike_invoices set note = 'x'").statement().await;
    let del = app.query("delete from spike_invoices").statement().await;
    rep.check("S7 app role insert allowed", ins.is_ok(), format!("{:?}", ins.err().map(|e| e.to_string())));
    rep.check("S7 app role update/delete denied", upd.is_err() && del.is_err(), "permission denied as expected");

    println!("\n{} failure(s)", rep.failures);
    if rep.failures > 0 { std::process::exit(1); }
    Ok(())
}

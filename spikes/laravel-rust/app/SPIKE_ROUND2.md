# Round-2 runtime spike — how to run

Spike code lives in `src/spike/`, `src/config/database.rs`, `database/tenant_migrations/` and `resources/js/pages/Spike/Invoices.tsx`. Results: `../RUNTIME_RESULTS.md`.

```bash
# PostgreSQL 16+ on 127.0.0.1:5432 (user postgres / password secret, adjust .env)
createdb erp2_landlord && createdb erp2_t_alpha && createdb erp2_t_beta
cp .env.example .env            # then: laravel key:generate  (or cargo run -- key:generate)
npm ci && npm run build

cargo run -- migrate --database landlord   # landlord set (users, sessions, cache, jobs)
cargo run -- tenants:migrate                # S5: tenant set on every tenant DB (run twice: 2nd run = 0)
cargo run -- spike:dispatch                 # S4: dispatch probes inside each tenant scope + one without tenant
cargo run -- queue:work --stop-when-empty   # worker in a separate process
cargo run -- spike:verify                   # expect: 0 failure(s)

cargo run -- serve --port 8000
# S9: http://alpha.localhost:8000/spike/invoices and http://beta.localhost:8000/spike/invoices
#     http://gamma.localhost:8000/spike/invoices -> 404 (unknown tenant)
```

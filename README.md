# Universal ERP Platform Blueprint
**One Platform. Every Business. Enterprise Ready.**

## Locked stack
- Core backend/system of record: PHP + Laravel.
- Frontend rendering: Laravel Blade.
- Interactivity: Vanilla JavaScript with ES Modules.
- Styling: Tailwind CSS; reusable internal Blade component library.
- Database: PostgreSQL; cache/queue support: Redis.
- Optional specialist runtimes: Rust (performance/systems), Go (distributed/integration), Python (OCR/AI/ML/analytics).
- Deployment: Docker; on-premise-first, cloud-ready.

Next.js, React, Vue, Inertia, Livewire, and mandatory SPA architecture are not project standards. RabbitMQ vs NATS remains open. Start with a Laravel modular monolith; do not create microservices without a measurable reason.

## Claude Code start
Read `CLAUDE.md`, `AGENTS.md`, `docs/PRD.md`, and `docs/ARCHITECTURE.md` before coding. Implement vertical slices, preserve module boundaries, and record material decisions as ADRs.

## Package map
`docs/` product and engineering specifications; `adr/` architecture decisions; `studio/` Studio specification; `reverse-engineering/` lawful research templates; `.claude/skills/` task-specific engineering guidance.

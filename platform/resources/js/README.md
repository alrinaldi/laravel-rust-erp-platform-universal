# Workspace UI

The workspace uses the existing host-bound Inertia session. The server supplies the available navigation keys, active view, visible companies, unit page and delegation options. The default overview shows five units. The organization view supports `q`, `sort=tree|name|code` and `page` in the query string. Filtering and paging currently happen in Rust after the scoped directory has been loaded. Company selection rotates the session and clears Inertia history. Workspace switching returns to the landlord selector so the tenant never receives another host's session.

Use `components/ui` for common controls and `components/app` for navigation and workflow components. Text keys live in `lib/i18n.ts` and `lib/auth.ts`. The language defaults to Indonesian and persists per tab and origin. Decimal inputs and props remain strings. Display helpers use exact string formatting with Intl. Currency policy and calculation remain server responsibilities.

## Local checks

Run from `platform/` with dependencies installed.

```sh
npm run types:check
npm run check
npm test
npm run build
npx playwright install chromium
npm run test:browser
```

With Chrome installed, use `PLAYWRIGHT_CHANNEL=chrome npm run test:browser` to use that browser instead. The Playwright suite intercepts requests and serves compiled assets with synthetic Inertia responses. It checks both languages, keyboard operation, focus restoration, responsive layout and serious or critical axe findings. Screenshots are saved to `test-results/`. Run `cargo test --offline --test tenancy` against the configured local PostgreSQL instance to verify the actual server-side navigation, session, scope and authorization behavior.

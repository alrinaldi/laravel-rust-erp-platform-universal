# Notification (M2)

Apply tenant migrations before serving the updated application. For example, run `cargo run -- tenants:migrate --tenant demo` from `platform/` for the demo tenant.

Select a company and open **Document notifications** from Overview. Access requires the same verified, company-wide document permission as the attachment endpoints. The inbox belongs to the signed-in user within the selected company. Revoking the permission blocks reads and preference changes.

## Delivery

Uploads and retention hold changes notify the uploader in the same transaction as the attachment, audit event and outbox append. The application passes the outbox UUID to `Notifier::deliver`. The tenant database enforces one decision per company, recipient and event. Conflicting reuse of an event for another template or resource fails with 409. The channel is in-app only.

The default is enabled. The language is chosen at delivery from the user's preference, company default, then tenant default. Version 1 has fixed Indonesian and English plain-text templates. Keep earlier renderers when introducing new versions. No filename, object key or document bytes enter the log. Suppressed deliveries stay out of the inbox even after re-enabling notifications.

## Workspace contract

- GET `/workspace/notifications` returns an encrypted-history Inertia page with up to 30 deliveries, newest first. Use the returned next UUID as the before query parameter.
- POST `/workspace/notifications/read` accepts company and delivery id. Repeat reads preserve the first read time. Unknown, suppressed and out-of-scope deliveries return 404.
- POST `/workspace/notifications/preferences` accepts company, enabled (on/off), locale (inherit/id/en) and lock_version (initially 0). Stale edits return 409. Each effective change writes audit and outbox records.

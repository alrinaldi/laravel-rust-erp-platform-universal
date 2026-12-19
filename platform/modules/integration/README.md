# Transactional outbox

The tenant database stores immutable company events in `int_outbox_events`. Pass the caller's transaction, authorized company and server correlation ID to `erp_integration::contracts::append`. The tenant UUID comes from the active context. A failed append aborts the originating command.

The envelope contains UUIDv7 event ID, tenant ID, company ID, correlation ID, UTC instant, event type, schema version and an object payload limited to 16 KiB in PostgreSQL's JSONB text representation. Provision the unprivileged role `erp_app` before migration for the explicit SELECT and INSERT grants. A statement trigger rejects UPDATE, DELETE and TRUNCATE.

## md.item.created v1

An initial registration emits one event with the same correlation ID as its audit record. The item ID identifies the resource. The event ID identifies this occurrence.

```json
{
  "item_id": "019b1111-0000-7000-8000-000000000002",
  "code": "COFFEE",
  "name": "Ground coffee",
  "base_uom": "KG",
  "lock_version": 0
}
```

This slice persists events only. Delivery, retry state, dead letters and consumer deduplication are pending. Keep any future mutable delivery state separate from the event body.

## md.partner.created v1

One event per successful company partner registration. Each role has its own payment term in calendar days. A null value means the role is absent. Zero means due on the invoice date. Consumers needing personal details must resolve the ID under company authorization.

```json
{
  "partner_id": "019b1111-0000-7000-8000-000000000004",
  "customer_days": 30,
  "supplier_days": 0,
  "lock_version": 0
}
```

## Document numbering v1

- `num.series.created` carries the series UUID in `series_id`, the immutable `prefix` and the configured `mode`.
- `num.number.assigned` carries `series_id`, `document_id`, `number` and `mode`. In fast mode the event confirms a committed reservation. Consumers must await a separate posting event before treating the document as posted.

Both events use the company and tenant from the envelope. Replaying a successful command emits no additional event.

## Documents v1

The payload of `doc.attachment.created` contains the attachment UUID in `attachment_id`. The payload of `doc.attachment.hold_changed` also includes `legal_hold` and the new `lock_version`. Resolve private metadata under company authorization. Download access is audited locally.

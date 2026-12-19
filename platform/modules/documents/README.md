# Company attachments (M2)

## Deployment

Apply `cargo run -- tenants:migrate` during deployment. Configure `DOCUMENTS_CLAMD_SOCKET` with the local Unix socket of an updated ClamAV daemon. The application user needs socket access and the daemon must accept a 5 MiB [INSTREAM](https://docs.clamav.net/manual/Usage/ClamdProtocol.html) request. Uploads fail with 503 when the scanner is absent, times out after ten seconds or returns an unexpected result.

Use Laravel's local private disk. Persist and back up `storage/app/private` together with tenant databases. Keep it outside the public web root. Replicas need the same private volume. This slice has no public file URLs or direct S3 integration.

Grant company-wide document access to an active member enrolled in MFA.

```sh
cargo run -- organization:access demo AC owner@example.com grant --role archivist
```

## Workspace HTTP contract

Use the selected company on its tenant host. Requests need the host-bound workspace session, verified MFA and the company-wide archivist role. POST uses the standard web CSRF checks. Send `Accept: application/json` for JSON errors.

| Endpoint | Behavior |
|---|---|
| POST /workspace/documents | Multipart fields company (selected UUID), key (fresh non-nil UUID) and file. Returns the attachment ID. |
| GET /workspace/documents | Up to 50 newest IDs first. Pass the last ID as the before query parameter for the next page. |
| GET /workspace/documents/download?id=UUID | Download as an attachment with no-store, nosniff and application/octet-stream. |

The upload limit is 5 MiB per file and 6 MiB per form. The handler allows 30 attempts per user per minute after form validation. Accept PDF, PNG and JPEG files with matching filename extension, detected signature and expected framing. Filenames allow ASCII letters, digits, spaces, periods, parentheses, hyphens and underscores up to 160 bytes. Names are display metadata only. The checks do not constitute a complete document parser.

A successful retry with the same company, uploader, key, filename and bytes returns the original ID. Changed content or filename conflicts. Every download checks the active company, expected tenant storage path, size and SHA-256 before delivery. Uploads and downloads are audited. Original names, hashes, paths and content are excluded from audit and integration events. Names and file contents may contain personal data.

## Retention and recovery

A trusted operator can apply or release a hold with the current lock version from the listing.

```sh
cargo run -- documents:hold demo AC ATTACHMENT_UUID enable 0
cargo run -- documents:hold demo AC ATTACHMENT_UUID disable 1
```

A hold blocks metadata deletion in PostgreSQL. There is no user deletion endpoint or automatic purge. Protect the underlying volume separately. The database transaction includes metadata, audit and outbox. The filesystem has no shared commit with PostgreSQL. An interrupted write or uncertain commit may leave an orphan. Reconcile the logged attachment UUID against the tenant database before deleting any object. Never delete a referenced file.

## Tests

Run `cargo test -p erp-documents` and `cargo test --test tenancy m1_demo` against the disposable local stack. The HTTP journey uses real multipart requests, an isolated fake disk and a test Unix socket that simulates ClamD. Check the deployed scanner and volume separately.

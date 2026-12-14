# Changelog

All notable changes to this crate are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow [Semantic Versioning](https://semver.org). While the version is 0.x, a breaking change raises the minor version.

## [0.3.0] - Unreleased

### Added

- `Video::available_actions`: the actions the Video can take now, each named by the `id` of a capability. It is read from the Video's own `meta`, which the API always sends; an answer without it is a decode error.
- A Folder from `folders().list()` has its `videos_count`. It is read from the Folder's own `meta`, which the Folder list and `folders().get()` send; it is `None` on a Folder from a write or an include.

### Changed

- Breaking: `capabilities().list()` returns a `CapabilitiesListResult` in place of a `Vec<Capability>`. The capabilities are in `data`; `meta.plan` says whether the Plan has webinars and the Studio, and `meta.test_account` is there for a test account's key, with when the account is deleted and the link that keeps it.
- Breaking: every id is a `String`, as the API now writes it: `team_id`, the `id` of `created_by`, `field_schema_id` (also where it is sent) and a transcript segment's `id` were `i64`.
- Breaking: an Operation's `progress.stages` is a map of stage name to its `status` and `percentage`, and a processing job's `stages` and a Video's `processing_stages` are maps of stage name to status, each in place of a `serde_json::Value`.
- A Folder id is sent as the text it is. An id made of digits used to be sent as a number.

### Removed

- Reading a number where the API says text, and `[]` where it says a map. The API sends neither any more, so each is now an `Error::InvalidField`.

## [0.2.0] - 2026-12-13

### Added

- `live_events()`: create, list, read, edit, reschedule and cancel Live Events; add, list, read and remove their registrations; make and revoke a Studio guest link. A new encoder event carries its `ingest` address and stream key.
- A registration's `join_url` and a Studio guest link's `url` are `Secret`s, since each lets its holder in.
- Webhook endpoints can subscribe to `live_event.scheduled`, `live_event.started`, `live_event.ended`, `live_event.cancelled`, `live_event.replay_ready` and `registration.created`.

## [0.1.0] - 2026-12-12

### Added

- A client for every operation of version 1 of the Lakeview API, with typed request bodies, filters and results. The API address can be set; the default is `https://withlakeview.com/api/v1`.
- Lists as streams (`ListStream`), with `next()` and `all()`. Cursor lists are read page by page, page-numbered lists whole before the first item.
- Uploads in parts with progress, pause and resume; an upload cost preview; audio track uploads.
- `operations().wait()` and `operations().track(id).max_polls(n)` to wait for an Operation. A limit of 0 polls is refused.
- Export downloads for one Video or the whole library, with progress. A download that fails or is dropped half way leaves no partial file.
- `webhooks::verify_signature` to check a webhook delivery without a web framework.
- One `Error` enum with `ApiErrorKind` for the API's error codes, and `is_retryable()`. The enum, its variants with fields and every struct you only read can gain members in a later version.
- An id that is empty, `.` or `..` is refused before a request is sent.
- A Folder's id is a `String` wherever it is read or sent, so one read from an answer goes into the next call as it is.
- Retries: up to 3 tries, 250 ms and 500 ms apart plus the wait the server asks for, with one idempotency key across the tries of a write. `live_streams().reserve_with_idempotency_key` and `screenings().create_with_idempotency_key` send your own key.
- An `X-Trace-Id` on every API request: your own through `Client::with_trace_id`, which must be a ULID, or a fresh ULID per call. A failed request's id is in `Error::trace_id()` and in the error's message.
- `videos().get_with_include` and `folders().get_with_include` to load related records, typed.
- Time limits: 3 s to connect and 8 s for an API answer; 300 s for a part upload; an export download fails after 60 s without a byte, with no limit on the whole transfer.
- `Secret` and `PresignedUrl`, which hide their values in `Debug` output. Credentials, presigned URLs and playback addresses that carry a viewer's token are read as one of the two.
- `test_accounts().create()` for a 12-hour test account.

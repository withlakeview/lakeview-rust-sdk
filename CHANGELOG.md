# Changelog

All notable changes to this crate are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow [Semantic Versioning](https://semver.org). While the version is 0.x, a breaking change raises the minor version.

## [0.1.0] - unreleased

### Added

- A client for every operation of version 1 of the Lakeview API, with typed request bodies, filters and results. The API address can be set; the default is `https://withlakeview.com/api/v1`.
- Lists as streams (`ListStream`), with `next()` and `all()`. Cursor lists are read page by page, page-numbered lists whole before the first item.
- Uploads in parts with progress, pause and resume; an upload cost preview; audio track uploads.
- `operations().wait()` and `operations().track(id).max_polls(n)` to wait for an Operation.
- Export downloads for one Video or the whole library, with progress.
- `webhooks::verify_signature` to check a webhook delivery without a web framework.
- One `Error` enum with `ApiErrorKind` for the API's error codes, and `is_retryable()`.
- Retries: up to 3 tries, 250 ms and 500 ms apart plus the wait the server asks for, with one idempotency key across the tries of a write.
- An `X-Trace-Id` on every API request: your own through `Client::with_trace_id`, or a fresh ULID per call. A failed request's id is in `Error::trace_id()` and in the error's message.
- `videos().get_with_include` and `folders().get_with_include` to load related records, typed.
- Time limits: 3 s to connect and 8 s for an API answer; 300 s for a part upload; an export download fails after 60 s without a byte, with no limit on the whole transfer.
- `Secret` and `PresignedUrl`, which hide their values in `Debug` output.
- `test_accounts().create()` for a 12-hour test account.

---
name: lakeview-rust-sdk
description: 'Use when writing Rust that calls Lakeview through the `lakeview` crate: uploading a video, listing or changing videos and folders, waiting on an Operation, previewing what a call costs, live streams, exports, stats, or verifying a Lakeview webhook. Also when Rust code uses `lakeview::Client` or a task says to use the Lakeview SDK from Rust. Do NOT use for the PHP, TypeScript or Go SDKs, or for raw HTTP calls to /api/v1 without the SDK.'
license: MIT
metadata:
  author: withlakeview
---

# Lakeview Rust SDK

The `lakeview` crate is the typed, async client for Lakeview's `/api/v1`. It needs Rust 1.85+ and the tokio runtime, and uses rustls (no OpenSSL).

```sh
cargo add lakeview
cargo add tokio --features macros,rt-multi-thread,time
```

## Client setup

```rust,no_run
fn make_client() -> Result<lakeview::Client, lakeview::Error> {
    let token = std::env::var("LAKEVIEW_API_TOKEN").unwrap_or_default();
    let lakeview = lakeview::Client::new(token)?;
    // Another address, version included:
    let _local = lakeview::Client::builder("test-token").base_url("http://localhost:8000/api/v1").build()?;
    Ok(lakeview)
}
```

- Each group of calls is a method of the client: `api_tokens()`, `assets()`, `audio_tracks()`, `capabilities()`, `exports()`, `field_schemas()`, `folders()`, `imports()`, `live_streams()`, `operations()`, `renditions()`, `screenings()`, `search()`, `stats()`, `team()`, `test_accounts()`, `uploads()`, `videos()`, `webhook_endpoints()`.
- A `Client` is cheap to clone; clones share one connection pool. An API request may take 8 seconds for its answer.
- Every call returns `Result<_, lakeview::Error>`. Ids are `&str` in and `String` out.
- Answers are in `lakeview::models`, request bodies and filters in `lakeview::params`. A params type starts from the required fields as the arguments of `new` and has one method per optional field; an unset field is left out, and a method taking an `Option` sends null for `None`, which clears the field.
- Enums with a closed set of values (`VideoStatus`, `OperationStatus`, ...) have an `Unknown(String)` variant for values added later; keep a catch-all arm.
- Tokens, stream keys and links that act as a credential are `lakeview::Secret`: `{:?}` hides the value, `.expose()` returns it.

## No token yet: test accounts

The call needs no token, so an empty one will do:

```rust,no_run
async fn test_account_client() -> Result<lakeview::Client, lakeview::Error> {
    let account = lakeview::Client::new("")?.test_accounts().create().await?;
    println!("Keep this account until {}: {}", account.expires_at, account.claim_url.expose());
    lakeview::Client::new(account.token.expose())
}
```

A test account lasts 12 hours. Its videos carry a TEST mark and play only in embeds on localhost. Opening the claim link keeps it as a free team; otherwise it is deleted with its videos. `account.mcp_url` and `account.claude_mcp_add` connect it to an MCP client.

## Uploads

`uploads().start(path)` returns an `Upload` builder; set what you need, then `.await` it. It creates the Upload Session, sends the parts and finalizes.

```rust,no_run
use lakeview::Flow;

async fn upload(lakeview: &lakeview::Client) -> Result<(), lakeview::Error> {
    let result = lakeview
        .uploads()
        .start("intro.mp4")
        .folder_id("folder-id") // optional
        .on_session(|session_id| println!("store {session_id} to resume later"))
        .on_progress(|progress| {
            println!("{} of {} bytes", progress.bytes_uploaded, progress.total_bytes);
            Flow::Continue // Flow::Pause stops after this part
        })
        .await?;
    if !result.complete {
        // Paused: continue with only the missing parts.
        let resumed = lakeview.uploads().resume(&result.session_id, "intro.mp4").await?;
        println!("{:?}", resumed.video_id());
        return Ok(());
    }
    println!("{:?}", result.video_id());
    Ok(())
}
```

- `Upload` options: `content_type(..)` (else taken from the file ending), `source_metadata(serde_json::Map)`, `folder_id(..)`, `on_progress(..)`, `on_session(..)`.
- `UploadResult` has `complete`, `session_id`, `video: Option<Video>` and `video_id()`.
- Other upload calls: `uploads().get(session_id)`, `uploads().cancel(session_id)`, `uploads().check_duplicate(content_hash)`.
- From a URL instead: `imports().create_from_url(&CreateImport::new(url))`, then poll `imports().get(id)` (its `video_ids` are the new videos); `imports().retry(id)` retries one that failed.
- An audio track: `audio_tracks().upload(video_id, path, duration_seconds)`.

### Waiting for the video

An upload returns once the file is in; Lakeview then processes it. Poll the video until it leaves `Pending` and `Processing`:

```rust,no_run
use lakeview::models::VideoStatus;
use std::time::Duration;

async fn wait_until_processed(lakeview: &lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
    let mut video = lakeview.videos().get(video_id).await?;
    while matches!(video.status, VideoStatus::Pending | VideoStatus::Processing) {
        tokio::time::sleep(Duration::from_secs(2)).await;
        video = lakeview.videos().get(video_id).await?;
    }
    println!("{}", video.status); // ready, failed, rejected, ...
    Ok(())
}
```

In a server, the `upload.completed` and `video.updated` webhooks avoid the polling.

## Operations

Long work (`reprocess`, `retry_failed`, `replace_source`) returns an `Operation`. `operations().wait(id)` polls at the pace the server asks for (at most `lakeview::DEFAULT_MAX_POLLS`, 600) and returns it once it has succeeded. `track(id)` gives a handle with your own limit.

```rust,no_run
use lakeview::Error;

async fn reprocess(lakeview: &lakeview::Client, video_id: &str) -> Result<(), Error> {
    let started = lakeview.videos().reprocess(video_id).await?;
    let tracked = lakeview.operations().track(started.id).max_polls(100);
    match tracked.wait().await {
        Ok(operation) => println!("{} {}", operation.id, operation.status),
        Err(Error::OperationFailed { operation_id, status, error_reason, .. }) => {
            eprintln!("{operation_id} ended {status}: {error_reason:?}");
        }
        Err(Error::OperationTimedOut { last_status, .. }) => {
            eprintln!("still {last_status}; call wait again later or read it with tracked.refresh()");
        }
        Err(error) => return Err(error),
    }
    Ok(())
}
```

- `TrackedOperation`: `id()`, `max_polls(n)` (0 fails with `Error::InvalidArgument`), `refresh()`, `wait()`.
- `operations().get(id)` reads it once; `operations().cancel(id)` cancels it.
- `Operation` fields: `id`, `r#type`, `status`, `status_reason`, `progress`, `result`, `error`, `poll_after_seconds`.

## Cost previews (dry runs)

Before work that uses metered quota, ask what it would cost. A preview changes nothing and returns `lakeview::models::OperationCost`.

| Preview | Real call |
|---|---|
| `uploads().preview(path, content_type)` | `uploads().start(path)` |
| `videos().preview_reprocess(id)` | `videos().reprocess(id)` |
| `videos().preview_retry_failed(id)` | `videos().retry_failed(id)` |
| `videos().preview_retranscribe(id, &Retranscribe::new())` | `videos().retranscribe(..)` |
| `videos().preview_transcribe_anyway(id)` | `videos().transcribe_anyway(id)` |
| `videos().preview_request_caption_translations(id, &body)` | `videos().request_caption_translations(..)` |

```rust,no_run
use lakeview::models::OperationCostVerdict;

async fn preview(lakeview: &lakeview::Client, video_id: &str) -> Result<bool, lakeview::Error> {
    let cost = lakeview.videos().preview_reprocess(video_id).await?;
    if cost.verdict == OperationCostVerdict::Denied {
        eprintln!("would be refused: {:?}", cost.reason);
        return Ok(false);
    }
    for meter in &cost.meters {
        println!("{} {} {}", meter.meter, meter.estimated_quantity, meter.unit);
    }
    if cost.would_incur_overage {
        println!("overage, estimated cents: {:?}", cost.estimated_cost);
    }
    Ok(true)
}
```

`verdict` is `Allowed`, `AllowedWithOverage` or `Denied`; also `would_cross_budget`. A quota or budget `ApiError` carries the same estimate in `cost`.

## Errors

`lakeview::Error` is one `#[non_exhaustive]` enum: keep a catch-all arm, and end a pattern that names fields with `..`. An error answer of the API is `Error::Api(Box<ApiError>)`; match on its `kind`.

```rust,no_run
use lakeview::{ApiErrorKind, Error};

async fn show_title(lakeview: &lakeview::Client, video_id: &str) -> Result<(), Error> {
    match lakeview.videos().get(video_id).await {
        Ok(video) => println!("{}", video.title),
        Err(Error::Api(api)) if api.kind == ApiErrorKind::ResourceNotFound => println!("No such video."),
        Err(Error::Api(api)) => {
            eprintln!("{} {} {:?} trace id {:?}", api.status, api.code, api.detail, api.trace_id);
            for entry in &api.errors {
                eprintln!("{:?} {:?} {:?}", entry.pointer, entry.parameter, entry.detail); // one per failed field
            }
            return Err(Error::Api(api));
        }
        Err(error) => return Err(error),
    }
    Ok(())
}
```

- `ApiError` fields: `kind`, `code` (as sent), `status`, `category: Option<ErrorCategory>`, `title`, `detail`, `remediation`, `retryable`, `retry_after_seconds`, `docs_url`, `cost`, `trace_id`, `errors: Vec<ApiErrorEntry>`.
- `ApiErrorKind` covers each API code (`ResourceNotFound`, `ValidationFailed`, `Unauthenticated`, `Forbidden`, `RateLimited`, `StorageQuotaExceeded`, `OverageBudgetExceeded`, ...) plus `Unknown`; `kind.as_str()` gives the code, `kind.category()` its group.
- Other variants: `Transport` (no answer), `Storage`, `ListPaging { retryable, .. }`, `MissingField`, `InvalidField`, `OperationFailed`, `OperationTimedOut`, `UnexpectedOperationStatus`, `UnsafeExportKey`, `ExportManifestMissing`, `ExportKeyDropped`, `InvalidArgument` (bad input, nothing sent), `Io`.
- Helpers: `error.is_retryable()`, `error.as_api()`, `error.trace_id()`.

## Retries, trace ids and idempotency

- A request is tried up to 3 times when the API says the error can be retried, or when no answer arrives. Only the last failure is returned. Do not add your own retry loop around a call.
- Every write carries one idempotency key across its tries, so a retry never applies a change twice. When a retry can come from a new call (a queued job that runs twice), pass your own key: `live_streams().reserve_with_idempotency_key(&body, key)` and `screenings().create_with_idempotency_key(&body, key)`.
- Every request carries an `X-Trace-Id`. A failed call has it in `error.trace_id()` and in its message: quote it to support. For your own id, make a traced client; it must be a ULID, or it is refused before anything is sent:

```rust,no_run
async fn traced(lakeview: &lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
    let traced = lakeview.with_trace_id("01JQ8Z5K3V9X2M4N6P8R0T1W3Y")?;
    if let Err(error) = traced.videos().get(video_id).await {
        eprintln!("trace id: {:?}", error.trace_id());
    }
    Ok(())
}
```

## Lists and pagination

A list method returns a `ListStream<T>` that asks for more pages as you read it. `next().await` gives `Option<Result<T, Error>>`, `all().await` collects everything, and it implements `futures_core::Stream`, so `futures` adapters work. After an error the stream ends.

```rust,no_run
use lakeview::models::VideosListQueryStatus;
use lakeview::params::VideosListQuery;

async fn list_ready(lakeview: &lakeview::Client) -> Result<(), lakeview::Error> {
    let mut videos = lakeview.videos().list_with(&VideosListQuery::new().status(VideosListQueryStatus::Ready));
    while let Some(video) = videos.next().await {
        let video = video?;
        println!("{} {}", video.id, video.title);
    }

    // One page with the list's totals:
    let page = lakeview.videos().page(1, &VideosListQuery::new()).await?;
    println!("{} of {}, page {} of {}", page.items.len(), page.total, page.current_page, page.last_page);
    Ok(())
}
```

- Lists: `videos().list()`/`list_with(..)`, `folders().list()`/`list_with(..)`/`top_level()`/`inside(id)`, `live_streams().list()`, `screenings().list()`, `stats().daily_rows()`/`live_rows()`/`viewers(id)` (and `_with` variants), `webhook_endpoints().dead_letters()`/`delivery_attempts()`.
- `VideosListQuery` filters: `folder_id`, `include_subfolders`, `tags`, `custom_fields_missing`, `not_matching_fields`, `search`, `status`, `origin`, `custom_fields`.
- `Page<T>` has `items`, `current_page`, `last_page`, `total` and the whole `meta`.

## Webhook verification

Lakeview signs each delivery's raw body in the `Signature` header. `lakeview::webhooks::verify_signature(secrets, body, signature)` needs no web framework:

```rust
/// Returns the HTTP status to answer the delivery with.
fn receive_webhook(body: &[u8], signature: Option<&str>) -> u16 {
    // While rotating a secret, list the old and the new one.
    let secrets = [std::env::var("LAKEVIEW_WEBHOOK_SECRET").unwrap_or_default()];
    if !lakeview::webhooks::verify_signature(&secrets, body, signature) {
        return 403;
    }
    // The signature is valid. Parse `body` and handle the event.
    204
}
```

- Pass the body exactly as received, before any JSON parsing. An empty secret never accepts a delivery.
- The signature covers only the body, so a delivery sent twice passes twice: ignore an event you already handled.
- Manage endpoints with `webhook_endpoints()`: `create(&WebhookEndpointInput::new(url, vec![WebhookEndpointInputSubscription::VideoCreated, WebhookEndpointInputSubscription::UploadCompleted]))`, `list`, `get`, `update`, `delete`, `rotate_secret`, `delivery_attempts`, `dead_letters`, `replay_dead_letter`. Group variants such as `Video` (`video.*`) and `V` (`*`) subscribe to many events.

## Quick reference

```rust,no_run
use lakeview::params::{ReserveLiveStream, UpdateScreening, VideoMetadata};

async fn tasks(lakeview: &lakeview::Client, video_id: &str, screening_id: &str) -> Result<(), lakeview::Error> {
    // Title and tags are required: update replaces them.
    lakeview.videos().update(video_id, &VideoMetadata::new("Launch", vec!["launch".to_owned()])).await?;
    lakeview.screenings().update(screening_id, &UpdateScreening::new().title("Launch day").label(None)).await?;

    let stream = lakeview.live_streams().reserve(&ReserveLiveStream::new("Town hall")).await?;
    println!("{} {}", stream.ingest.server_url, stream.ingest.stream_key.expose()); // the key is in this answer only
    lakeview.live_streams().go_live(&stream.id).await?;

    let exported = lakeview.exports().video(video_id, "backup").tiers(["renditions"]).await?;
    println!("{} files", exported.downloaded_keys.len());
    Ok(())
}
```

- Videos: `get`, `get_with_include(id, &["renditions", "assets"])`, `list`, `page`, `create`, `update`, `delete`, `archive`, `move_to_folder`, `playback`, `renditions`, `replace_source`, `reprocess`, `retry_failed`, `retranscribe`, `transcribe_anyway`, `transcript`, `correct_transcript`, `export_transcript`, `request_caption_translations`, `replace_chapters`, `public_link`/`turn_on_public_link`/`turn_off_public_link`, `watch_links`/`create_watch_link`/`revoke_watch_link`, `tags`/`rename_tag`/`delete_tag`.
- Folders: `list`, `top_level`, `inside`, `get`, `get_with_include`, `create`, `update`, `move_to`, `delete`, `share_links`, `create_share_link`, `revoke_share_link`.
- Exports: `exports().video(id, dir)` and `exports().library(dir)` are builders with `tiers`, `max_polls`, `on_progress`; awaited, they download into the folder.
- Also: `screenings()`, `search().query(..)`, `stats()`, `team()` (usage, storage, overage budget, embed origins), `assets()`, `capabilities().list()`, `field_schemas().list()`, `api_tokens()`.

The crate reference lists every call and type: https://docs.rs/lakeview

## Testing code that uses the SDK

Start a small HTTP server on localhost that answers as Lakeview would, and point a client at it:

```rust,no_run
fn test_client() -> Result<lakeview::Client, lakeview::Error> {
    lakeview::Client::builder("test-token").base_url("http://127.0.0.1:4010/api/v1").build()
}
```

For a quick start without a real token, use a test account (above).

## When this is not enough

- API reference: https://withlakeview.com/docs/api
- All docs: https://withlakeview.com/docs
- `capabilities().list()` reports what the current token's team can do, in `data`. Its `meta.plan` says whether the Plan has webinars and the Studio; `meta.test_account` is there for a test account's key.

---
name: lakeview-rust-sdk
description: 'Use when writing Rust that calls Lakeview through the `lakeview` crate: uploading a video, listing or changing videos and folders, reading an Operation until it ends, asking what a call costs, live streams, live events, exports, stats, or verifying a Lakeview webhook. Also when Rust code uses `lakeview::Client` or a task says to use the Lakeview SDK from Rust. Do NOT use for the PHP, TypeScript or Go SDKs, or for raw HTTP calls to /api/v1 without the SDK.'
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

- Each group of calls is a method of the client: `api_tokens()`, `assets()`, `audio_tracks()`, `capabilities()`, `exports()`, `field_schemas()`, `folders()`, `imports()`, `live_events()`, `live_streams()`, `operations()`, `renditions()`, `screenings()`, `search()`, `stats()`, `team()`, `test_accounts()`, `uploads()`, `videos()`, `viewers()`, `webhook_endpoints()`.
- A `Client` is cheap to clone; clones share one connection pool. Each try allows 8 seconds for a GET answer, 30 seconds for writes and export reads, and 300 seconds for requests carrying a file.
- By default, calls return `Result<_, lakeview::Error>`. Ids are `&str` in and `String` out.
- Answers are in `lakeview::models`, request bodies and filters in `lakeview::params`. A params type starts from the required fields as the arguments of `new` and has one method per optional field; an unset field is left out, and a method taking an `Option` sends null for `None`, which clears the field.
- When a successful answer leaves out a field the API always sends or sends it as null, read it as the type's empty value. For example, a Video's `search_listing` reads as `false` and its `status` as `VideoStatus::Unknown("")`. Optional fields read as `None`.
- Enums with a closed set of values (`VideoStatus`, `OperationStatus`, ...) have an `Unknown(String)` variant for values added later; keep a catch-all arm.
- Whatever lets its holder in is a `lakeview::Secret`: `{:?}` hides the value, `.expose()` returns it. That is a token, a stream key, a signing secret, and a link that carries one: a join link, a guest link, a watch link, a Folder share link, a playback address, and a test account's `claim_url` and `claude_mcp_add`. A presigned URL is a `lakeview::PresignedUrl`, which hides its query string the same way.
- The SDK only sends calls. It does not poll, wait or download: read a status and loop yourself.

## No token yet: test accounts

The call needs no token, so an empty one will do:

```rust,no_run
async fn test_account_client() -> Result<lakeview::Client, lakeview::Error> {
    let account = lakeview::Client::new("")?.test_accounts().create().await?;
    println!("Keep this account until {}: {}", account.expires_at, account.claim_url.expose());
    lakeview::Client::new(account.token.expose())
}
```

A test account lasts 12 hours. Its videos carry a TEST mark and play only in embeds on localhost. Opening the claim link keeps it as a free team; otherwise it is deleted with its videos. `account.mcp_url` and `account.claude_mcp_add` connect it to an MCP client; `claude_mcp_add` holds the token.

## Uploads

`uploads().start(path, content_type)` returns an `Upload` builder; set what you need, then `.await` it. It creates the Upload Session, sends the parts and finalizes. The content type is the file's own, such as `video/mp4`; the SDK reads nothing from the file's name, and Lakeview says which types it takes.

```rust,no_run
async fn upload(lakeview: &lakeview::Client) -> Result<(), lakeview::Error> {
    let result = lakeview
        .uploads()
        .start("intro.mp4", "video/mp4")
        .folder_id("folder-id") // optional
        .on_progress(|progress| println!("{} of {} bytes", progress.bytes_uploaded, progress.total_bytes))
        .await?;
    println!("{}", result.video.id);
    Ok(())
}
```

- `Upload` options: `source_metadata(serde_json::Map)`, `folder_id(..)`, `on_progress(..)`.
- `UploadResult` has `session_id` and `video`.
- An upload runs to its end or fails. Use `uploads().start(path, content_type).send_with_session_id().await` to get `Err((error, Some(id)))` for every error after the SDK reads the session. Lakeview may have finalized the upload even if the SDK could not read the response.
- Check `uploads().get(&id).await?` first. For `completed`, read `video_id`. For `uploading`, use `uploads().resume(&id, path)` with the same file. It sends the missing parts and requests finalization even if no parts were missing. You can also create the session with `uploads().create_session(..)` and save its id before sending the file.
- Other upload calls: `uploads().get(session_id)`, `uploads().cancel(session_id)`, `uploads().check_duplicate(content_hash)`.
- The single steps, when you send the parts yourself: `uploads().create_session(&CreateUploadSession::new(file_name, file_size, VideoMimeType::VideoMp4))`, `uploads().resume_session(session_id)`, `uploads().finalize(session_id, &FinalizeUploadSession::new(parts))`. A session's `presigned_urls` say where each part goes.
- From a URL instead: `imports().create_from_url(&CreateImport::new(Secret::new(url)))`, then poll `imports().get(id)` (its `video_ids` are the new videos); `imports().retry(id)` retries one that failed.
- An audio track: `audio_tracks().upload(video_id, "spanish.mp3", "audio/mpeg", duration_seconds)`; Lakeview takes aac, mp3 and wav.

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

In a server, the `video.updated` webhook avoids the polling: the video is ready when `data.attributes.status` is `ready`, and `data.id` is its ID. Every later change to the video sends `video.updated` too, so handle repeats. `processing.completed` carries the processing job, not the video's ID.

## Operations

Long work (`reprocess`, `retry_failed`, `replace_source`) returns an `Operation`. Read it again with `operations().get(id)` until its status is final; `poll_after_seconds` is how long the API asks you to wait, and is `None` once it has ended.

```rust,no_run
use lakeview::models::OperationStatus;
use std::time::Duration;

async fn reprocess(lakeview: &lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
    let mut operation = lakeview.videos().reprocess(video_id).await?;
    // Bound the loop in real code: a deadline, or a number of reads.
    while matches!(operation.status, OperationStatus::Queued | OperationStatus::Running) {
        let seconds = operation.poll_after_seconds.unwrap_or(2).max(1) as u64;
        tokio::time::sleep(Duration::from_secs(seconds)).await;
        operation = lakeview.operations().get(&operation.id).await?;
    }
    match &operation.status {
        OperationStatus::Succeeded => println!("{} done", operation.id),
        status => eprintln!("{} ended {status}: {:?}", operation.id, operation.error),
    }
    Ok(())
}
```

- `operations().cancel(id)` cancels it.
- `Operation` fields: `id`, `r#type`, `status`, `status_reason`, `progress`, `result`, `error`, `poll_after_seconds`, `cost`.

## Exports

The SDK lists what to download; you download it. Each object has a `key` (a relative path to store it under) and a presigned `url`.

```rust,no_run
use lakeview::models::{CreateExportTier, ExportOperationStatus};
use lakeview::params::CreateExport;
use std::time::Duration;

async fn export(lakeview: &lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
    // One Video: the list comes back at once.
    let manifest = lakeview.exports().manifest_for_video(video_id).await?;
    for object in &manifest.objects {
        println!("{} {}", object.key, object.url.expose());
    }

    // Every Video: start the export, then read it until it has ended.
    let mut export = lakeview.exports().create(&CreateExport::new().tiers(vec![CreateExportTier::Renditions])).await?;
    while matches!(export.status, ExportOperationStatus::Queued | ExportOperationStatus::Running) {
        let seconds = export.poll_after_seconds.unwrap_or(2).max(1) as u64;
        tokio::time::sleep(Duration::from_secs(seconds)).await;
        export = lakeview.exports().get(&export.id).await?;
    }
    if let Some(manifest) = &export.manifest {
        println!("{} files", manifest.objects.len());
    }
    Ok(())
}
```

- Send a presigned URL no `Authorization` header. The URLs expire; `exports().get(id)` signs them again on every read.
- A `key` comes from the API: check that it stays inside your folder before you write to it.
- `manifest_for_video_with(id, &ExportsManifestForVideoQuery::new().tiers(vec![ExportsManifestForVideoQueryTier::Renditions]))` adds the encoded Renditions.

## Dry runs: what a call would cost

Before work that uses metered quota, ask what it would cost. A dry run changes nothing and returns `lakeview::models::CostEstimate`.

| Dry run | Real call |
|---|---|
| `uploads().create_session_dry_run(&CreateUploadSession::new(..))` | `uploads().start(path, content_type)` |
| `videos().reprocess_dry_run(id)` | `videos().reprocess(id)` |
| `videos().retry_failed_dry_run(id)` | `videos().retry_failed(id)` |
| `videos().retranscribe_dry_run(id, &Retranscribe::new())` | `videos().retranscribe(..)` |
| `videos().transcribe_anyway_dry_run(id)` | `videos().transcribe_anyway(id)` |
| `videos().request_caption_translations_dry_run(id, &body)` | `videos().request_caption_translations(..)` |

```rust,no_run
use lakeview::models::CostEstimateVerdict;

async fn dry_run(lakeview: &lakeview::Client, video_id: &str) -> Result<bool, lakeview::Error> {
    let cost = lakeview.videos().reprocess_dry_run(video_id).await?;
    if cost.verdict == CostEstimateVerdict::Denied {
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

`verdict` is `Allowed`, `AllowedWithOverage` or `Denied`; also `would_cross_budget`.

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

- `ApiError` fields: `kind`, `code` (as sent), `status`, `category: Option<ErrorCategory>`, `title`, `detail`, `remediation`, `retryable`, `retry_after_seconds`, `docs_url`, `trace_id`, `errors: Vec<ApiErrorEntry>`.
- `ApiErrorKind` covers each API code (`ResourceNotFound`, `ValidationFailed`, `Unauthenticated`, `Forbidden`, `RateLimited`, `StorageQuotaExceeded`, `OverageBudgetExceeded`, ...) plus `Unknown`; `kind.as_str()` gives the code. `category` is the group the answer names.
- Only missing required `data`, a resource's `id` or a list's paging fields give `Error::MissingField`. The SDK does not retry the call.
- Other variants: `Transport` (no answer), `Storage`, `ListPaging { retryable, .. }`, `InvalidField`, `InvalidArgument` (bad input, nothing sent), `Io`.
- Helpers: `error.is_retryable()`, `error.as_api()`, `error.trace_id()` (the id Lakeview gave the request, on an API error: quote it to support).

## Retries and idempotency

- A request is tried up to 3 times when the API says the error can be retried, or when no answer arrives. Only the last failure is returned. Do not add your own retry loop around a call.
- Every write carries one idempotency key across its tries, so a retry never applies a change twice. A second call is a second change, unless both carry the same key of your own: `lakeview.with_idempotency_key("order-42")?.videos().delete(id)` (1 to 255 printable ASCII characters). One key is for one write; the uploads in parts are several and refuse it. Lakeview reads no key for a few writes, such as making a test account, and ignores yours there.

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
    Ok(())
}
```

- Lists: `videos().list()`/`list_with(..)`, `folders().list()`/`list_with(..)`, `live_events().list()`/`registrations(id)`, `live_streams().list()`, `screenings().list()`, `stats().daily_rows()`/`live_rows()`/`viewers(id)` (and `_with` variants), `webhook_endpoints().dead_letters()`/`delivery_attempts()`.
- `VideosListQuery` filters: `folder_id`, `include_subfolders`, `tags`, `custom_fields_missing`, `not_matching_fields`, `search`, `status`, `origin`, `custom_fields`. `tags`, `custom_fields_missing` and `origin` each take a `Vec`; an empty one is not sent.
- Related records: `include(vec![VideosListQueryInclude::Renditions, VideosListQueryInclude::Folder])` on the query fills `renditions`, `assets`, `audio_tracks`, `latest_processing_job` and `folder` of each Video. One Video takes it through `videos().get_with(id, &VideosGetQuery::new().include(..))`, a Folder through `folders().get_with(..)`; without it those fields are empty.
- `FoldersListQuery::new().parent_id(id)` lists the Folders directly inside one; `parent_id("null")` lists those in no Folder.
- A list has no page call and no totals: read it to its end, or stop reading when you have enough.

## Webhook verification

Lakeview signs each delivery twice with the endpoint's secret: `Lakeview-Signature` (`t=<seconds>,v1=<hex>`, the HMAC-SHA256 of the time, a dot and the raw body) and `Signature` (the HMAC-SHA256 of the raw body alone). `lakeview::webhooks::verify(secrets, body, signature, timestamped_signature, &Check::default())` needs no web framework:

```rust
/// Returns the HTTP status to answer the delivery with.
fn receive_webhook(body: &[u8], signature: Option<&str>, timestamped_signature: Option<&str>) -> u16 {
    use lakeview::webhooks::{verify, Check};
    // While rotating a secret, list the old and the new one.
    let secrets = [std::env::var("LAKEVIEW_WEBHOOK_SECRET").unwrap_or_default()];
    if !verify(&secrets, body, signature, timestamped_signature, &Check::default()) {
        return 403;
    }
    // The delivery is signed and fresh. Parse `body` and handle the event.
    204
}
```

- Pass the body exactly as received, before any JSON parsing. An empty secret never accepts a delivery.
- A delivery with `Lakeview-Signature` is judged by it alone and refused when its time is more than 5 minutes from the clock (`Check::default().tolerance(..)`).
- A delivery without it passes on `Signature` alone, which a replayed delivery also does: use `Check::default().require_timestamp()` to refuse it. `verify_signature` checks `Signature` alone and gives no replay protection.
- A delivery can arrive twice inside the tolerance: ignore a `meta.event_id` you already handled.
- Manage endpoints with `webhook_endpoints()`: `create(&WebhookEndpointInput::new(url, vec![WebhookSubscription::VideoCreated, WebhookSubscription::UploadCompleted]))`, `list`, `get`, `update`, `delete`, `rotate_secret`, `delivery_attempts`, `dead_letters`, `replay_dead_letter`. Group variants such as `Video` (`video.*`) and `V` (`*`) subscribe to many events.

## Links that allow downloads

A watch link opens one Video and a Folder share link opens a Folder. Both are for watching only, unless you allow downloads:

```rust,no_run
use lakeview::models::WatchLinkExpiry;
use lakeview::params::{AllowsDownload, CreateFolderShareLink, CreateWatchLink};

async fn share(lakeview: &lakeview::Client, video_id: &str, folder_id: &str) -> Result<(), lakeview::Error> {
    let link = lakeview
        .videos()
        .create_watch_link(video_id, &CreateWatchLink::new(WatchLinkExpiry::V7d).allows_download(true))
        .await?;
    println!("{} {}", link.url.expose(), link.allows_download); // the url is in this answer only

    let shared = lakeview
        .folders()
        .create_share_link(folder_id, &CreateFolderShareLink::new(WatchLinkExpiry::V7d).allows_download(true))
        .await?;

    // Change the choice on a link that was already sent. Its address stays the same.
    lakeview.videos().update_watch_link(&link.id, &AllowsDownload::new(false)).await?;
    lakeview.folders().update_share_link(&shared.id, &AllowsDownload::new(false)).await?;
    Ok(())
}
```

- Anyone who has such a link can save the source file, with no login. Some recordings are for watching only through every link.
- Allowing downloads needs a paid plan, and a watch link with a `viewer_watermark` cannot have it: both answer `ValidationFailed`. Turning it off works on every plan.
- After you turn it off, a download address that someone already got works for up to 24 hours.
- `allows_download` is also on each link of `watch_links` and `share_links`. A revoked or expired link cannot be changed.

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

    println!("{video_id}");
    Ok(())
}
```

- Videos: `get`, `list`, `create`, `update`, `delete`, `archive`, `move_to_folder`, `playback`, `renditions`, `replace_source`, `reprocess`, `retry_failed`, `retranscribe`, `transcribe_anyway`, `transcript`, `correct_transcript`, `export_transcript`, `request_caption_translations`, `replace_chapters`, `public_link`/`turn_on_public_link`/`turn_off_public_link`, `watch_links`/`create_watch_link`/`update_watch_link`/`revoke_watch_link`, `tags`/`rename_tag`/`delete_tag`.
- Folders: `list`, `get`, `create`, `update`, `r#move`, `delete`, `share_links`, `create_share_link`, `update_share_link`, `revoke_share_link`.
- Captions: `assets().attach(video_id, &CreateCaption::new("en", lakeview::FilePart { name, bytes }))` and `assets().update(asset_id, &EditCaption::new(file))` send the file as multipart; also `for_video`, `get`, `delete`.
- Live Events: `live_events()` has `create`, `list`, `get`, `update`, `reschedule`, `cancel`, `registrations`, `create_registration`, `get_registration`, `delete_registration`, `send_registration_link` (emails the join link again), `create_guest_link`, `revoke_guest_link`, and for PDFs shared with the viewers `files`, `add_file`, `share_file` (once the event is live), `replace_file`, `delete_file`.
- `viewers().delete(viewer_ref)` removes one person from the record of who watched. It cannot be undone.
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
- `capabilities().list()` returns one `Capability`: `actions` is what the current token's team can do, `plan` says whether the Plan has webinars and the Studio, and `test_account` is there for a test account's key.

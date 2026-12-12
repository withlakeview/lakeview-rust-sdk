# Lakeview Rust SDK

The Lakeview Rust SDK is a typed, async client for the [Lakeview](https://withlakeview.com) API. It covers every operation in the API: videos, uploads, operations, live streams, screenings, exports, webhooks and the rest. You pass a file path or an id and get back plain structs. It sends your API token, adds an idempotency key to every write, retries what is safe to retry, and turns each API error into one `Error` enum.

## Requirements

- Rust 1.85 or newer
- The [tokio](https://tokio.rs) runtime
- A Lakeview API token, made in the Lakeview dashboard, with the abilities your calls need

## Install

```sh
cargo add lakeview
cargo add tokio --features macros,rt-multi-thread
```

The crate uses rustls, so it needs no OpenSSL.

Make a client with your token. Keep the token out of your source; an environment variable is the usual place:

```rust,no_run
# fn main() -> Result<(), lakeview::Error> {
let token = std::env::var("LAKEVIEW_API_TOKEN").unwrap_or_default();
let lakeview = lakeview::Client::new(token)?;
# Ok(())
# }
```

The client talks to `https://withlakeview.com/api/v1`. To use another address, set it on the builder, version included:

```rust,no_run
# fn main() -> Result<(), lakeview::Error> {
# let token = String::new();
let lakeview = lakeview::Client::builder(token)
    .base_url("http://localhost:8000/api/v1")
    .build()?;
# Ok(())
# }
```

A `Client` is cheap to clone, and the clones share one connection pool. Make one and pass it around.

No account yet? `test_accounts().create()` makes a 12-hour test account and answers once with its API token. The call needs no token of your own, so an empty one will do for it:

```rust,no_run
# async fn run() -> Result<(), lakeview::Error> {
let account = lakeview::Client::new("")?.test_accounts().create().await?;
let lakeview = lakeview::Client::new(account.token.expose())?;
// The claim link hands over the account, so it is a secret too: show it on purpose.
println!("keep the account: {}", account.claim_url.expose());
# Ok(())
# }
```

A test account's Videos carry a TEST mark and play only in embeds on localhost. Open the claim link to keep the account as a Free Team; otherwise it is deleted with its Videos after 12 hours.

## Quick start

```rust,no_run
#[tokio::main]
async fn main() -> Result<(), lakeview::Error> {
    let lakeview = lakeview::Client::new(std::env::var("LAKEVIEW_API_TOKEN").unwrap_or_default())?;

    // Upload a file. The SDK splits it into parts and finishes the upload.
    let upload = lakeview.uploads().start("intro.mp4").await?;
    let video_id = upload.video_id().expect("the upload was not paused");

    // Read the video back.
    let video = lakeview.videos().get(video_id).await?;
    println!("{} {}", video.title, video.status);

    // List every video. The list asks for pages by itself.
    let mut videos = lakeview.videos().list();
    while let Some(video) = videos.next().await {
        let video = video?;
        println!("{} {}", video.id, video.title);
    }
    Ok(())
}
```

Each answer is a struct from `lakeview::models` (`Video`, `LiveStream`, `Operation`, ...) with public fields named as the API names them, such as `video.created_at`. Request bodies are in `lakeview::models` too and filters in `lakeview::params`; each starts from the fields the API requires and has one method for each of the others:

```rust,no_run
# async fn run(lakeview: lakeview::Client) -> Result<(), lakeview::Error> {
use lakeview::params::CreateVideo;
use lakeview::params::VideosListQuery;

let body = CreateVideo::new("Town hall").description(Some("Recorded in May.".into()));
let video = lakeview.videos().create(&body).await?;

let query = VideosListQuery::new().search("town hall");
let found = lakeview.videos().list_with(&query).all().await?;
# Ok(())
# }
```

## Guide

Each part of the API has its own entry point on the client: `videos()`, `uploads()`, `imports()`, `operations()`, `folders()`, `search()`, `live_streams()`, `screenings()`, `exports()`, `webhook_endpoints()`, `stats()`, `team()`, `api_tokens()`, `assets()`, `audio_tracks()`, `renditions()`, `field_schemas()`, `capabilities()` and `test_accounts()`.

Request bodies and filters are in `lakeview::params`, and what the calls return in `lakeview::models`.

A Video or Folder comes without its related records unless you ask for them. `get_with_include` asks, and the records arrive typed on the result:

```rust,no_run
# async fn run(lakeview: lakeview::Client) -> Result<(), lakeview::Error> {
let video = lakeview.videos().get_with_include("vid-1", &["renditions", "assets"]).await?;
println!("{} renditions", video.renditions.len());
let folder = lakeview.folders().get_with_include("12", &["subfolders", "videos"]).await?;
println!("{} videos", folder.videos.len());
# Ok(())
# }
```

### Lists

A list is a `ListStream`. It has two methods of its own, `next()` for one item at a time and `all()` for the whole list as a `Vec`. It is also a `Stream` from `futures`, so the adapters of `StreamExt` and `TryStreamExt` work on it (from the `futures` crate, or `futures-util` as here):

```rust,no_run
# async fn run(lakeview: lakeview::Client) -> Result<(), lakeview::Error> {
use futures_util::TryStreamExt;

let mut busy_days = lakeview.stats().daily_rows().try_filter(|row| std::future::ready(row.plays > 100));
while let Some(row) = busy_days.try_next().await? {
    println!("{} {}", row.date, row.plays);
}
# Ok(())
# }
```

A list read by cursor (the stats rows) arrives page by page, so you can stop early without reading the rest. A list read by page number (videos, folders, live streams, screenings, webhook history) can shift while it is read. The SDK reads such a list whole before it hands out the first item, keeps an item it saw twice once, and reads the list again when it got shorter. After an error the stream ends.

To show one page at a time, `videos().page(page, &query)` returns a single `Page` with its items and the list's totals.

### Uploads

`uploads().start(path)` uploads a file as a new video. The parts go up one at a time. Add `on_progress` to be called with an `UploadProgress` after each part, and return `Flow::Pause` from it to stop there:

```rust,no_run
# async fn run(lakeview: lakeview::Client) -> Result<(), lakeview::Error> {
use lakeview::Flow;

let upload = lakeview
    .uploads()
    .start("talk.mp4")
    .on_progress(|progress| {
        println!("{} of {} bytes", progress.bytes_uploaded, progress.total_bytes);
        if progress.parts_completed == 2 { Flow::Pause } else { Flow::Continue }
    })
    .await?;

if !upload.complete {
    // Later, with the same file. Only the missing parts are sent.
    let upload = lakeview.uploads().resume(&upload.session_id, "talk.mp4").await?;
    println!("{:?}", upload.video_id());
}
# Ok(())
# }
```

`uploads().preview(path, None)` tells you whether a file fits your quota and what it will cost, without uploading anything.

### Operations

Slow changes, such as reprocessing a video, return an `Operation`. `operations().wait()` polls it at the pace the server asks for and returns once it has succeeded:

```rust,no_run
# async fn run(lakeview: lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
let operation = lakeview.videos().reprocess(video_id).await?;
let done = lakeview.operations().wait(&operation.id).await?;
# Ok(())
# }
```

It returns `Error::OperationFailed` when the operation ends `failed` or `cancelled`, and `Error::OperationTimedOut` when it is still running after its last poll. The limit is 600 polls. To set your own, track the operation:

```rust,no_run
# async fn run(lakeview: lakeview::Client, operation_id: &str) -> Result<(), lakeview::Error> {
let done = lakeview.operations().track(operation_id).max_polls(30).wait().await?;
# Ok(())
# }
```

### Live streams

`live_streams().reserve()` returns a `LiveStreamCredential` whose `ingest` holds the `server_url` and `stream_key` for your encoder. Only this response carries the key, so store it. `go_live()`, `end()` and `playback()` take the stream's id.

```rust,no_run
# async fn run(lakeview: lakeview::Client) -> Result<(), lakeview::Error> {
use lakeview::params::ReserveLiveStream;

let stream = lakeview.live_streams().reserve(&ReserveLiveStream::new("Town hall")).await?;
let server = &stream.ingest.server_url;
let key = stream.ingest.stream_key.expose();
# Ok(())
# }
```

### Exports

`exports().library(folder)` asks Lakeview for an export of the whole library, waits for it, and downloads every file into the folder. `exports().video(video_id, folder)` does the same for one video. Add `tiers(["renditions"])` to include the encoded renditions, and `on_progress` to be called after each file:

```rust,no_run
# async fn run(lakeview: lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
let outcome = lakeview.exports().video(video_id, "backup").tiers(["renditions"]).await?;
println!("{} files", outcome.downloaded_keys.len());
# Ok(())
# }
```

Each file is written beside its final place and moved there when complete, so a failed download leaves no partial file.

### Webhooks

Lakeview signs each webhook with HMAC-SHA256 over the raw body, in a `Signature` header. `lakeview::webhooks::verify_signature` checks it. It needs no web framework: give it your secrets, the body exactly as it arrived (before any JSON parsing) and the header's value.

```rust
/// Returns the HTTP status to answer with.
fn receive(secrets: &[String], body: &[u8], signature_header: Option<&str>) -> u16 {
    if !lakeview::webhooks::verify_signature(secrets, body, signature_header) {
        return 403;
    }
    // Parse `body` and handle the event here.
    204
}

let secrets = vec!["whsec_current".to_owned()];
assert_eq!(receive(&secrets, b"{}", None), 403);
assert_eq!(receive(&secrets, b"{}", Some("not the signature")), 403);
```

It returns `false` when the header is missing, when no secret is set, or when the signature does not match. The signature covers only the body, so a delivery sent twice passes both times: make your handler ignore an event it has already handled. To rotate the secret without refusing deliveries already queued under the old one, pass both, new and old, and remove the old one once those deliveries stop.

### Secrets

API tokens, stream keys and webhook signing secrets come back as a `Secret`, and storage links as a `PresignedUrl`. Printing either with `{:?}` hides the value, so it cannot reach a log by accident. Call `.expose()` where you need the value itself. The client's own `Debug` output hides its token the same way.

### Testing your app

The SDK has no built-in fake. Any API address can be set, so in a test, start a small HTTP server on localhost that answers as Lakeview would, and point the client at it:

```rust,no_run
# fn main() -> Result<(), lakeview::Error> {
let lakeview = lakeview::Client::builder("test-token")
    .base_url("http://127.0.0.1:4010/api/v1")
    .build()?;
# Ok(())
# }
```

The SDK waits 250 ms and 500 ms between the tries of a failing request, so a fake that answers 5xx or 429 makes that test slower.

## Errors and retries

Every call returns `Result<_, lakeview::Error>`. `Error` is one enum, marked non-exhaustive, so keep a catch-all arm:

```rust,no_run
# async fn run(lakeview: lakeview::Client) {
use lakeview::{ApiErrorKind, Error};

match lakeview.videos().get("01jq8z5k3v9x2m4n6p8r0t1w3y").await {
    Ok(video) => println!("{}", video.title),
    Err(Error::Api(api)) if api.kind == ApiErrorKind::RateLimited => {
        println!("slow down for {:?} seconds", api.retry_after_seconds);
    }
    Err(Error::Api(api)) => eprintln!("the API answered {}: {api}", api.status),
    Err(error) if error.is_retryable() => eprintln!("try again later: {error}"),
    Err(error) => eprintln!("{error}"),
}
# }
```

`Error::Api` is an error answer of the API. Its `ApiError` carries the server's `code`, `status`, `category`, `title`, `detail`, `remediation`, `retryable`, `retry_after_seconds` and `docs_url`, and `kind`, an `ApiErrorKind` with one variant for each error code the API documents (`Unknown` for any other). The other variants are not about an error answer: `Transport` (no answer arrived), `OperationFailed` and `OperationTimedOut` from `wait()`, `Storage` and the export errors, `ListPaging`, `MissingField` and `InvalidField`, `InvalidArgument` and `Io`.

`error.is_retryable()` says whether doing the same call again can succeed.

The SDK retries by itself first. A request is tried up to 3 times in all when the server marks the error as retryable (a 429 or a 5xx when the server says nothing), or when no answer arrives. It waits 250 ms before the second try and 500 ms before the third, plus the time the server asks for, at most 300 seconds. Only the last failure is returned. Every write sends one idempotency key for all its tries, so a retry never applies a change twice. Two separate calls never share a key.

An upload that fails part-way can be resumed when you kept its session id: `on_session(|id| ...)` on the upload gives it to you before the first part is sent.

Time limits: 3 seconds to connect to the API and 8 seconds for its answer. A part upload has 300 seconds. An export download has no limit on the whole transfer, so a large file can finish on a slow line; it fails, and is tried again, when no byte arrives for 60 seconds.

`Error::MissingField` means a successful response left out a field the API always sends. The request may still have succeeded on the server, so read the resource again before you repeat a write. `Error::ListPaging` means a list kept changing while it was read; when its `retryable` is true, call the list again.

### Trace ids

Every API request carries an `X-Trace-Id` header, so one action can be followed across your logs and Lakeview's. Without one of your own, each call gets a fresh ULID, and all tries of that call carry the same one. To set your own, make a client with it:

```rust,no_run
# async fn run(lakeview: lakeview::Client) {
let traced = lakeview.with_trace_id("01JQ8Z5K3V9X2M4N6P8R0T1W3Y");
if let Err(error) = traced.videos().get("01jq8z5k3v9x2m4n6p8r0t1w3y").await {
    eprintln!("{error}");
    eprintln!("trace id: {:?}", error.trace_id());
}
# }
```

When a request fails, `Error::trace_id()` returns its id, and the error's message names it. Quote it when you write to support. Requests to storage (upload parts, export downloads) never carry a trace id or your API token.

## Versioning and support

Releases follow [Semantic Versioning](https://semver.org) and are listed in [CHANGELOG.md](https://github.com/withlakeview/lakeview-rust-sdk/blob/main/CHANGELOG.md). While the version is 0.x, a breaking change raises the minor version (0.1 to 0.2), so `lakeview = "0.1"` takes fixes and new features without breaking changes. Raising the minimum Rust version is a breaking change too. The SDK speaks version 1 of the Lakeview API.

Report a bug or ask a question in [GitHub issues](https://github.com/withlakeview/lakeview-rust-sdk/issues). For your Lakeview account, write to support@withlakeview.com.

## Documentation

- API reference: [withlakeview.com/docs/api](https://withlakeview.com/docs/api)
- All docs: [withlakeview.com/docs](https://withlakeview.com/docs)

## Development

```sh
cargo test
bash scripts/gate.sh    # everything the maintainers check before a push
```

The gate formats, lints, builds the docs, runs the tests on stable Rust and on Rust 1.85, and packages the crate. It also compares the API spec and the shared test cases with the maintainers' own copy; without that copy beside this checkout it prints a note and skips that step. The git hooks in `lefthook.yml` are the maintainers': outside contributors run the gate themselves and push with `LEFTHOOK=0` set.

## Licence

MIT. See [LICENSE](https://github.com/withlakeview/lakeview-rust-sdk/blob/main/LICENSE).

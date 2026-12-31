# Lakeview Rust SDK

The Rust client for the [Lakeview](https://withlakeview.com) video API. Upload videos, manage your library, run live streams, export your files and receive webhooks, with every call and answer typed.

## Install

```sh
cargo add lakeview
cargo add tokio --features macros,rt-multi-thread,time
```

It needs Rust 1.85 or newer and the [tokio](https://tokio.rs) runtime. It uses rustls, so it needs no OpenSSL.

## Quick start

Save this as `src/main.rs`, with a video named `intro.mp4` in the project folder:

```rust,no_run
use lakeview::models::VideoStatus;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), lakeview::Error> {
    let token = std::env::var("LAKEVIEW_API_TOKEN").expect("set LAKEVIEW_API_TOKEN to your API token");
    let lakeview = lakeview::Client::new(token)?;

    // Upload the file. The SDK splits it into parts and finishes the upload.
    let upload = lakeview.uploads().start("intro.mp4", "video/mp4").await?;
    let video_id = &upload.video.id;

    // Lakeview now processes the video. Ask every two seconds until it is done.
    let mut video = lakeview.videos().get(video_id).await?;
    while matches!(video.status, VideoStatus::Pending | VideoStatus::Processing) {
        tokio::time::sleep(Duration::from_secs(2)).await;
        video = lakeview.videos().get(video_id).await?;
    }

    println!("{} {} {}", video.id, video.title, video.status);
    Ok(())
}
```

Run it with an API token from the Lakeview dashboard. It prints the video's id, its title and `ready`.

```sh
LAKEVIEW_API_TOKEN=<your token> cargo run
```

## No account yet?

Ask for a test account. The call needs no token, so an empty one will do: in the quick start, make the client with `test_account_client().await?`.

```rust,no_run
async fn test_account_client() -> Result<lakeview::Client, lakeview::Error> {
    let account = lakeview::Client::new("")?.test_accounts().create().await?;
    println!("Keep this account: {}", account.claim_url.expose());
    lakeview::Client::new(account.token.expose())
}
```

A test account lasts 12 hours. Its videos carry a TEST mark and play only in embeds on localhost. Open the claim link to keep the account as a free team; otherwise it is deleted with its videos.

Whatever lets its holder in comes back as a `Secret`: a token, a stream key, a signing secret, and a link that carries one, such as the claim link, a join link, a watch link or a playback address. Printing one with `{:?}` hides the value, and `.expose()` returns it. A presigned URL is a `PresignedUrl`, which hides its query string the same way.

## Common tasks

Each snippet is a function that takes the `lakeview` client from the quick start. `video_id` is the id of one of your videos.

### List videos

A list asks for more pages as you read it. `all()` returns every item at once, and the list is also a `Stream`, so the adapters of the `futures` crate work on it.

```rust,no_run
async fn list_videos(lakeview: &lakeview::Client) -> Result<(), lakeview::Error> {
    let mut videos = lakeview.videos().list();
    while let Some(video) = videos.next().await {
        let video = video?;
        println!("{} {} {}", video.id, video.title, video.status);
    }
    Ok(())
}
```

### Show upload progress

`on_progress` is called after each part. The second argument of `start` is the file's content type, which Lakeview checks: the SDK reads nothing from the file's name.

```rust,no_run
async fn upload_with_progress(lakeview: &lakeview::Client) -> Result<(), lakeview::Error> {
    let upload = lakeview
        .uploads()
        .start("intro.mp4", "video/mp4")
        .on_progress(|progress| println!("{} of {} bytes", progress.bytes_uploaded, progress.total_bytes))
        .await?;
    println!("{}", upload.video.id);
    Ok(())
}
```

### Continue an upload that failed

Call `send_with_session_id()` to keep the Upload Session id. Until the SDK reads the session, errors return `Err((error, None))`. Every later error returns `Err((error, Some(id)))`. This includes a successful finalization whose response the SDK could not read.

Check `uploads().get(&id).await?` first. If the status is `completed`, read the session's `video_id`. If it is `uploading`, call `uploads().resume(&id, file).await` with the same file. It sends the missing parts and asks Lakeview to finalize even if no parts were missing.

```rust,no_run
async fn upload_that_can_continue(lakeview: &lakeview::Client) -> Result<(), lakeview::Error> {
    let file = "intro.mp4";
    match lakeview.uploads().start(file, "video/mp4").send_with_session_id().await {
        Ok(upload) => println!("{}", upload.video.id),
        Err((error, session_id)) => {
            if let Some(id) = session_id {
                // Check lakeview.uploads().get(&id).await before resuming.
                println!("Upload Session {id}");
            }
            return Err(error);
        }
    }
    Ok(())
}
```

You can also create the session yourself and keep its id before sending the file. To replace an existing Video's Source, chain `.replace_video_id(Some(video_id.to_owned()))` onto `CreateUploadSession::new(...)` before calling `create_session`.

```rust,no_run
use lakeview::models::VideoMimeType;
use lakeview::params::CreateUploadSession;

async fn upload_with_saved_session(lakeview: &lakeview::Client) -> Result<(), lakeview::Error> {
    let size = std::fs::metadata("intro.mp4")?.len() as i64;
    let body = CreateUploadSession::new("intro.mp4", size, VideoMimeType::VideoMp4);
    let session = lakeview.uploads().create_session(&body).await?;
    // Store session.id. After a failure, this same call goes on where the upload stopped.
    let upload = lakeview.uploads().resume(&session.id, "intro.mp4").await?;
    println!("{}", upload.video.id);
    Ok(())
}
```

### Handle an error

Calls return `Result<_, lakeview::Error>` by default. An error answer from the API is `Error::Api`, and its `kind` is the API's error code.

```rust,no_run
use lakeview::{ApiErrorKind, Error};

async fn show_title(lakeview: &lakeview::Client, video_id: &str) -> Result<(), Error> {
    match lakeview.videos().get(video_id).await {
        Ok(video) => println!("{}", video.title),
        Err(Error::Api(api)) if api.kind == ApiErrorKind::ResourceNotFound => println!("No such video."),
        Err(error) => return Err(error),
    }
    Ok(())
}
```

The enum can grow, so keep a catch-all arm. Every variant and what it carries is in the [crate reference](https://docs.rs/lakeview/latest/lakeview/enum.Error.html).

### Go live

`reserve()` returns the address and the stream key for your encoder. Only this answer has the key, so store it.

```rust,no_run
use lakeview::params::ReserveLiveStream;

async fn go_live(lakeview: &lakeview::Client) -> Result<(), lakeview::Error> {
    let stream = lakeview.live_streams().reserve(&ReserveLiveStream::new("Town hall")).await?;
    println!("{} {}", stream.ingest.server_url, stream.ingest.stream_key.expose());

    // Once your encoder is sending, open the stream to viewers.
    lakeview.live_streams().go_live(&stream.id).await?;
    println!("Watch at {}", stream.watch_url);
    Ok(())
}
```

### Run a webinar

A Live Event is a webinar with its own page, where people sign up with a form. Create it, add people yourself if they signed up elsewhere, and see afterwards who watched. A join link and a guest link let their holder in, so keep them out of your logs.

```rust,no_run
use lakeview::models::BroadcastSource;
use lakeview::params::{AddLiveEventRegistration, StoreLiveEvent};

async fn run_a_webinar(lakeview: &lakeview::Client) -> Result<(), lakeview::Error> {
    let events = lakeview.live_events();
    let event = events
        .create(&StoreLiveEvent::new(BroadcastSource::Encoder, "Product launch", "2027-03-01T15:00:00Z"))
        .await?;
    println!("{:?}", event.page_url);
    // An encoder event comes with its server address and stream key, in this answer only.
    if let Some(ingest) = &event.ingest {
        println!("{} {}", ingest.server_url, ingest.stream_key.expose());
    }

    // Each person gets their own join link, shown only in the answer that adds them.
    // Lakeview emails it to them unless you call `.notify(false)`.
    let person = AddLiveEventRegistration::new("Ada", "Lovelace", "ada@example.com");
    let registration = events.create_registration(&event.id, &person).await?;
    println!("{}", registration.join_url.expose());

    // After the event, each registration says who attended and for how long.
    let mut people = events.registrations(&event.id);
    while let Some(person) = people.next().await {
        let person = person?;
        println!("{:?} {} {}", person.email, person.attended, person.minutes_watched);
    }
    Ok(())
}
```

Share PDFs with the viewers of an event. A file added before the event is seen by your Team only, until you share it once the event is live. A file added while the event is live, or after it, is shared straight away.

```rust,no_run
use lakeview::params::UploadEventFile;
use lakeview::FilePart;

async fn share_the_slides(lakeview: &lakeview::Client, event_id: &str, pdf: Vec<u8>) -> Result<(), lakeview::Error> {
    let events = lakeview.live_events();
    let slides = events.add_file(event_id, &UploadEventFile::new(FilePart::new("slides.pdf", pdf))).await?;

    // Once the event is live:
    events.share_file(event_id, &slides.id).await?;

    for file in events.files(event_id).await? {
        println!("{} {} {}", file.name, file.is_shared, file.opens_count);
    }
    Ok(())
}
```

`replace_file` puts a new version in the place of a file, and `delete_file` removes it. Lakeview checks each file for viruses before it saves it.

`update`, `reschedule` and `cancel` change a scheduled event. A `studio` event takes guest speakers backstage through `create_guest_link`, and `revoke_guest_link` turns the link off. The `live_event.*`, `registration.created` and `registration.cancelled` webhooks tell you when an event is scheduled, starts, ends, is cancelled or has its replay ready, and when someone signs up or cancels.

### Wait for an operation

Long work, such as `videos().reprocess()`, returns an `Operation`. Read it again with `operations().get()` until its status is final. `poll_after_seconds` is how long the API asks you to wait.

```rust,no_run
use lakeview::models::OperationStatus;
use std::time::Duration;

async fn reprocess(lakeview: &lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
    let mut operation = lakeview.videos().reprocess(video_id).await?;
    while matches!(operation.status, OperationStatus::Queued | OperationStatus::Running) {
        let seconds = operation.poll_after_seconds.unwrap_or(2).max(1) as u64;
        tokio::time::sleep(Duration::from_secs(seconds)).await;
        operation = lakeview.operations().get(&operation.id).await?;
    }
    println!("{} {}", operation.id, operation.status);
    Ok(())
}
```

### Export your files

`exports().manifest_for_video()` lists a video's stored files, each with a presigned download URL. Download them with the HTTP client you already use. `exports().create()` starts an export of every video you have; read it with `exports().get()` until it has succeeded, and its `manifest` holds the same list.

```rust,no_run
async fn list_export(lakeview: &lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
    let manifest = lakeview.exports().manifest_for_video(video_id).await?;
    for object in &manifest.objects {
        // `expose()` is the whole URL. Send it no Authorization header.
        println!("{} {}", object.key, object.url.expose());
    }
    Ok(())
}
```

### Receive a webhook

`verify` says whether a delivery is signed with your endpoint's secret. It needs no web framework: give it your secrets, the body exactly as it arrived and the values of the `Signature` and `Lakeview-Signature` headers.

```rust
use lakeview::webhooks::{verify, Check};

/// Returns the HTTP status to answer the delivery with.
fn receive_webhook(body: &[u8], signature: Option<&str>, timestamped_signature: Option<&str>) -> u16 {
    let secrets = [std::env::var("LAKEVIEW_WEBHOOK_SECRET").unwrap_or_default()];
    if !verify(&secrets, body, signature, timestamped_signature, &Check::default()) {
        return 403;
    }
    // The delivery is signed and fresh. Parse `body` and handle the event.
    204
}
```

Lakeview signs each delivery twice, with the same secret:

- `Lakeview-Signature` carries the time of sending and a signature over that time and the body. `verify` refuses it when the time is more than 5 minutes from your server's clock, earlier or later. So a delivery that someone captured stops passing 5 minutes after Lakeview sent it. Keep your server's clock right. `Check::default().tolerance(Duration::from_secs(120))` sets another limit.
- `Signature` is a signature over the body alone. It carries no time, so it passes for ever.

Lakeview sends `Lakeview-Signature` with every delivery. When present, that header alone decides whether the delivery passes. By default, `verify` refuses a delivery without `Lakeview-Signature`. Without the time, the delivery could be a captured one sent again.

If a proxy drops `Lakeview-Signature` or test fixtures use `Signature` alone, pass `&Check::default().allow_missing_timestamp()` to `verify` until you fix the proxy or fixtures. This option will be removed in a later release.

Lakeview plans to stop sending the body-only `Signature` header. It will give notice first; no date is set.

Inside the 5 minutes a captured delivery still passes, and Lakeview itself can deliver an event twice. So keep the `meta.event_id` of each event you handle, and ignore one you have seen.

`verify_signature(secrets, body, signature)` checks the `Signature` header alone and gives no protection against a replay. An empty secret never accepts a delivery.

### Everything else

Folders, search, screenings, imports, stats, captions and dry runs work the same way. Each is a method of the client, and the [crate reference](https://docs.rs/lakeview) lists every call.

## Good to know

### Retries

A request is tried up to 3 times when the API says the error can be retried, or when no answer arrives. Every write carries one idempotency key across its tries, so a retry never applies a change twice. Only the last failure is returned.

When a retry can come from a new call, such as a queued job that runs twice, give the write your own key:

```rust,no_run
async fn remove(lakeview: &lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
    lakeview.with_idempotency_key(format!("remove-{video_id}"))?.videos().delete(video_id).await
}
```

A key is for one write, not for an upload in parts, which is several. A few writes are not protected by any key, such as making a test account: Lakeview reads none for them, yours included.

### Trace ids

Lakeview gives every request a trace id. A failed call has it in `error.trace_id()` and in its message: quote it when you write to support.

```rust,no_run
async fn show_trace_id(lakeview: &lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
    if let Err(error) = lakeview.videos().get(video_id).await {
        eprintln!("trace id: {:?}", error.trace_id());
    }
    Ok(())
}
```

### Optional and null fields

In an answer, an optional field that is absent or null reads as `None`. If an older Lakeview leaves out a field the API always sends or sends it as null, the field reads as its type's empty value. For example, a Video's `search_listing` reads as `false`, its `status` as `VideoStatus::Unknown("")` and an Export Manifest's `skipped` as an empty list. The same rule applies inside nested objects and in `meta`.

Only missing required `data`, a resource's `id` or a list's paging fields give `Error::MissingField`. The SDK does not retry the call.

A request starts from the fields the API requires and has one method for each of the others: a field you do not set stays as it is, and passing `None` clears a field that can be cleared.

```rust,no_run
use lakeview::params::UpdateScreening;

async fn rename_screening(lakeview: &lakeview::Client, screening_id: &str) -> Result<(), lakeview::Error> {
    let changes = UpdateScreening::new().title("Launch day").label(None);
    lakeview.screenings().update(screening_id, &changes).await?;
    Ok(())
}
```

### Client options

| Option | Purpose |
|---|---|
| `Client::builder(token).base_url(url).build()` | The API address, version included. Defaults to `https://withlakeview.com/api/v1`. |

A `Client` is cheap to clone, and the clones share one connection pool. Each try allows 8 seconds for a GET answer and 30 seconds for a write. Both `exports().get()` and `exports().manifest_for_video()` also get 30 seconds. A request carrying a file has 300 seconds.

### Testing your app

Start a small HTTP server on localhost that answers as Lakeview would, and point a client at it.

```rust,no_run
fn test_client() -> Result<lakeview::Client, lakeview::Error> {
    lakeview::Client::builder("test-token").base_url("http://127.0.0.1:4010/api/v1").build()
}
```

## For coding agents

Install the SDK's agent skill into your project with `npx skills add withlakeview/lakeview-rust-sdk`.

## Documentation

- Crate reference: [docs.rs/lakeview](https://docs.rs/lakeview)
- API reference: [withlakeview.com/docs/api](https://withlakeview.com/docs/api)
- All docs: [withlakeview.com/docs](https://withlakeview.com/docs)

## Versioning and support

Releases follow [Semantic Versioning](https://semver.org) and are listed in the [changelog](https://github.com/withlakeview/lakeview-rust-sdk/blob/main/CHANGELOG.md). While the version is 0.x, a breaking change raises the minor version, so the requirement that `cargo add` writes takes fixes and new features only. Raising the minimum Rust version is a breaking change too.

Report a bug or ask a question in [GitHub issues](https://github.com/withlakeview/lakeview-rust-sdk/issues). For your Lakeview account, write to support@withlakeview.com.

## Development

```sh
cargo test               # the tests, and the snippets in this file
bash scripts/gate.sh     # fmt, clippy, docs, tests on stable and on Rust 1.85, the package
```

## Licence

MIT. See [LICENSE](https://github.com/withlakeview/lakeview-rust-sdk/blob/main/LICENSE).

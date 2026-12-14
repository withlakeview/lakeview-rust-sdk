//! The rules no conformance case can show: what must never be printed, what storage
//! must never be sent, trace ids, and how a download reaches the disk.

use super::conformance::{play, Played};
use super::spec::sample_of;
use super::{case, case_response, video_json, Answer, Fake, Piece, Sent, BASE_URL};
use crate::generated::models::{ExportManifest, OperationCostVerdict, UploadSession};
use crate::http::{jitter, ApiResponse, API_TIME_LIMITS, DOWNLOAD_TIME_LIMITS, STORAGE_TIME_LIMITS};
use crate::{ApiErrorKind, Client, Error, PresignedUrl, Secret};
use futures_util::StreamExt;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// A token no other text of a test contains.
const SECRET_TOKEN: &str = "lv_live_s3cr3t-token-value";

const CROCKFORD: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

fn error_json(code: &str, detail: &str) -> Value {
    json!({ "errors": [{ "status": "400", "code": code, "title": "Refused", "detail": detail }] })
}

fn video_answer(id: &str) -> Answer {
    Answer::json(200, json!({ "data": video_json(id) }))
}

/// Whether a text is a ULID: 26 characters of Crockford base 32, the first one at most 7.
fn is_ulid(text: &str) -> bool {
    text.len() == 26 && text.chars().all(|c| CROCKFORD.contains(c)) && text.as_bytes()[0] <= b'7'
}

/// Everything an error says about itself.
fn shown(error: &Error) -> String {
    format!("{error} {error:?}")
}

fn trace_ids(requests: &[Sent]) -> Vec<String> {
    requests.iter().map(|sent| sent.trace_id().to_owned()).collect()
}

fn api_requests(fake: &Fake) -> Vec<Sent> {
    fake.requests().into_iter().filter(Sent::is_api).collect()
}

fn storage_requests(fake: &Fake) -> Vec<Sent> {
    fake.requests().into_iter().filter(|sent| !sent.is_api()).collect()
}

/// A manifest with the one object `key`, fetched from `url`.
fn manifest(key: &str, url: &str) -> Value {
    let mut manifest = case_response("exports/video", 0);
    let mut object = manifest["objects"][0].clone();
    object["key"] = json!(key);
    object["url"] = json!(url);
    manifest["objects"] = json!([object]);
    manifest
}

const OBJECT_URL: &str = "https://storage.example.test/a/source.mp4?X-Amz-Signature=sig-secret";

/// Every file under a folder, by its path from there.
fn files_under(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).expect("the folder can be read") {
        let entry = entry.expect("the folder can be read");
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type().expect("the entry has a type").is_dir() {
            found.extend(files_under(&entry.path()).into_iter().map(|inner| format!("{name}/{inner}")));
        } else {
            found.push(name);
        }
    }
    found.sort();
    found
}

// --- What must never be printed ---------------------------------------------

#[tokio::test]
async fn the_api_token_is_in_no_error_and_no_debug_output() {
    let answers = vec![
        Answer::json(401, error_json("unauthenticated", "The token is not valid.")),
        Answer::text(500, "<html>Bad gateway</html>"),
        Answer::text(500, "<html>Bad gateway</html>"),
        Answer::text(500, "<html>Bad gateway</html>"),
        Answer::NoAnswer,
        Answer::NoAnswer,
        Answer::NoAnswer,
        Answer::json(200, json!({})),
        Answer::json(200, json!({ "data": [], "meta": { "last_page": 3, "total": 9 } })),
    ];
    let fake = Fake::new(answers);
    let client = Client::over(BASE_URL, SECRET_TOKEN, Box::new(fake.clone()), Box::new(fake.clone()));

    let mut errors = Vec::new();
    for _ in 0..4 {
        errors.push(client.videos().get("vid-1").await.expect_err("the answer is an error"));
    }
    errors.push(client.videos().list().all().await.expect_err("the list cannot be read"));
    let kinds: Vec<&str> = errors.iter().map(|error| error.as_api().map_or("", |api| api.kind.as_str())).collect();
    assert_eq!(kinds, ["unauthenticated", "unknown", "", "", ""]);
    assert!(matches!(errors[2], Error::Transport { .. }));
    assert!(matches!(errors[3], Error::MissingField { .. }));
    assert!(matches!(errors[4], Error::ListPaging { .. }));
    assert_eq!(fake.left_over(), 0);

    for sent in fake.requests() {
        assert_eq!(sent.header("Authorization"), Some(format!("Bearer {SECRET_TOKEN}").as_str()));
    }
    for error in &errors {
        assert!(!shown(error).contains(SECRET_TOKEN), "{error:?}");
    }
    for text in [
        format!("{client:?}"),
        format!("{:?}", client.with_trace_id("01JQ8Z5K3V9X2M4N6P8R0T1W3Y").expect("a ULID or blank")),
        format!("{:?}", client.videos()),
        format!("{:?}", client.operations().track("op-1")),
        format!("{:?}", client.uploads().start("clip.mp4")),
        format!("{:?}", client.exports().library("out")),
        format!("{:?}", Client::builder(SECRET_TOKEN)),
        format!("{:?}", Client::new(SECRET_TOKEN).expect("the client can be built")),
    ] {
        assert!(!text.contains(SECRET_TOKEN), "{text}");
    }
    assert!(format!("{client:?}").contains(BASE_URL));
}

#[tokio::test]
async fn a_presigned_query_is_in_no_storage_error() {
    let failing = [
        "uploads/part-403-is-not-retried",
        "uploads/part-gives-up-after-three-tries",
        "uploads/part-no-answer-three-times",
        "uploads/part-without-etag",
        "exports/object-404-is-not-retried",
        "exports/object-gives-up-after-three-tries",
        "exports/expired-url-gives-up-after-two-refetches",
    ];
    for id in failing {
        let Played { outcome, .. } = play(&case(id), Fake::client).await;
        let error = outcome.expect_err("the case ends in a storage error");
        assert!(matches!(error, Error::Storage { .. }), "{id}: {error:?}");
        let text = shown(&error);
        assert!(!text.contains("X-Amz-Signature") && !text.contains('?'), "{id}: {text}");
        // The part that is safe to print is there, so the failure can be found.
        assert!(text.contains("https://storage.example.test/"), "{id}: {text}");
    }
}

#[test]
fn a_presigned_query_is_in_no_debug_output_of_a_model() {
    let session = ApiResponse { status: 201, body: case_response("uploads/whole-file", 0) };
    let session: UploadSession = session.one().expect("the Upload Session can be read");
    let urls = session.presigned_urls.as_ref().expect("the session has presigned URLs");
    assert_eq!(urls[0].url.expose(), "https://storage.example.test/uploads/u-1/parts/1?X-Amz-Signature=sig-1");
    let text = format!("{session:?}");
    assert!(text.contains("https://storage.example.test/uploads/u-1/parts/1"), "{text}");
    assert!(!text.contains("X-Amz-Signature") && !text.contains("sig-1"), "{text}");

    let export = ApiResponse { status: 200, body: case_response("exports/video", 0) };
    let export: ExportManifest = export.whole().expect("the manifest can be read");
    assert_eq!(export.objects[0].url.expose(), "https://storage.example.test/a/source.mp4?X-Amz-Signature=a1");
    let text = format!("{export:?} {:?}", export.objects[0]);
    assert!(text.contains("https://storage.example.test/a/source.mp4"), "{text}");
    assert!(!text.contains("X-Amz-Signature"), "{text}");

    let video = ApiResponse { status: 200, body: json!({ "data": video_json("vid-1") }) };
    let video: crate::models::Video = video.one().expect("the Video can be read");
    let thumbnail = video.thumbnail_url.as_ref().expect("the Video has a thumbnail");
    assert!(thumbnail.expose().contains("X-Amz-Signature=abc"));
    assert!(!format!("{video:?}").contains("X-Amz-Signature"));
}

#[test]
fn a_playback_address_with_a_token_is_in_no_debug_output_of_a_model() {
    let mut live = sample_of("LivePlaybackResource", "live-1");
    live["attributes"]["master_url"] = json!("https://play.example.test/jwt-secret/hls/master.m3u8");
    live["attributes"]["whep_url"] = json!("https://relay.example.test/relay/live-1/whep?token=whep-secret");
    let live = ApiResponse { status: 200, body: json!({ "data": live }) };
    let live: crate::models::LivePlayback = live.one().expect("the playback can be read");
    let whep = live.whep_url.as_ref().expect("the playback has a WHEP address");
    assert_eq!(whep.expose(), "https://relay.example.test/relay/live-1/whep?token=whep-secret");
    let master = live.master_url.as_ref().expect("the playback has an HLS address");
    assert_eq!(master.expose(), "https://play.example.test/jwt-secret/hls/master.m3u8");
    let text = format!("{live:?}");
    assert!(text.contains("https://relay.example.test/relay/live-1/whep"), "{text}");
    assert!(!text.contains("whep-secret") && !text.contains("jwt-secret"), "{text}");

    let mut playback = sample_of("PlaybackResource", "vid-1");
    let fields = ["playlist_url", "storyboard_url", "chapters_url", "chapters_json_url"];
    for field in fields {
        playback["attributes"][field] = json!(format!("https://play.example.test/jwt-secret/{field}"));
    }
    let playback = ApiResponse { status: 200, body: json!({ "data": playback }) };
    let playback: crate::models::Playback = playback.one().expect("the playback can be read");
    let playlist = playback.playlist_url.as_ref().expect("the playback has a playlist");
    assert_eq!(playlist.expose(), "https://play.example.test/jwt-secret/playlist_url");
    assert!(!format!("{playback:?}").contains("jwt-secret"), "{playback:?}");

    let shown_once = [("CreatedWatchLinkResource", "url"), ("CreatedFolderShareLinkResource", "url")];
    for (schema, field) in shown_once.into_iter().chain([("LiveHostPreviewGrantResource", "grant")]) {
        let mut sample = sample_of(schema, "made-1");
        sample["attributes"][field] = json!("https://play.example.test/watch/link-secret");
        let decode = crate::generated::models::MODELS.iter().find(|(name, _, _)| *name == schema).expect("a model").2;
        let text = decode(&sample).expect("the model can be read");
        assert!(text.contains("Secret(..)") && !text.contains("link-secret"), "{schema}: {text}");
    }
}

#[test]
fn a_secret_and_a_presigned_url_do_not_print_themselves() {
    let secret = Secret::new("whsec_do-not-print");
    assert_eq!(format!("{secret:?}"), "Secret(..)");
    assert_eq!(format!("{:?}", Some(&secret)), "Some(Secret(..))");
    assert_eq!(secret.expose(), "whsec_do-not-print");
    assert_eq!(Secret::from("a"), Secret::new("a"));

    let url = PresignedUrl::new("https://storage.example.test/a/source.mp4?X-Amz-Signature=sig-secret#part");
    assert_eq!(format!("{url:?}"), "PresignedUrl(https://storage.example.test/a/source.mp4?..)");
    assert_eq!(url.to_string(), "https://storage.example.test/a/source.mp4");
    assert_eq!(url.without_query(), "https://storage.example.test/a/source.mp4");
    assert_eq!(url.expose(), "https://storage.example.test/a/source.mp4?X-Amz-Signature=sig-secret#part");
    // A fragment alone is cut as well: nothing after the path is printed.
    let url = PresignedUrl::new("https://storage.example.test/a#sig-secret");
    assert_eq!(url.to_string(), "https://storage.example.test/a");
}

// --- Idempotency ------------------------------------------------------------

#[tokio::test]
async fn two_calls_never_share_an_idempotency_key() {
    let fake = Fake::new(vec![Answer::empty(204), Answer::empty(204), Answer::empty(204)]);
    let client = fake.client();
    for _ in 0..3 {
        client.videos().delete("vid-1").await.expect("the Video is deleted");
    }
    let requests = fake.requests();
    let keys: Vec<&str> =
        requests.iter().map(|sent| sent.header("Idempotency-Key").expect("a write has a key")).collect();
    assert_eq!(keys.iter().collect::<HashSet<_>>().len(), 3, "{keys:?}");
    for key in keys {
        // A version 4 UUID: 8-4-4-4-12 hex digits, the version and the variant in their places.
        let groups: Vec<&str> = key.split('-').collect();
        assert_eq!(groups.iter().map(|group| group.len()).collect::<Vec<_>>(), [8, 4, 4, 4, 12], "{key}");
        assert!(key.chars().all(|c| c == '-' || c.is_ascii_digit() || ('a'..='f').contains(&c)), "{key}");
        assert!(groups[2].starts_with('4') && "89ab".contains(&groups[3][..1]), "{key}");
    }
}

// --- Downloads --------------------------------------------------------------

/// Downloads the one object `key` of a Video's export into `out`.
async fn export_one(fake: &Fake, out: &Path, key: &str) -> Result<crate::ExportOutcome, Error> {
    let outcome = fake.client().exports().video("vid-1", out).await?;
    assert_eq!(outcome.downloaded_keys, [key]);
    Ok(outcome)
}

#[tokio::test]
async fn a_download_is_written_to_a_temporary_file_and_moved_when_complete() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let out = folder.path().join("out");
    let seen = Arc::new(Mutex::new(Vec::new()));
    let look = {
        let (out, seen) = (out.clone(), seen.clone());
        Piece::Look(Box::new(move || seen.lock().unwrap().extend(files_under(&out))))
    };
    let body = vec![Piece::Bytes(b"source".to_vec()), look, Piece::Bytes(b"-bytes".to_vec())];
    let fake = Fake::new(vec![
        Answer::json(200, manifest("teams/t1/source.mp4", OBJECT_URL)),
        Answer::empty(200).header("content-length", "12").pieces(body),
    ]);
    export_one(&fake, &out, "teams/t1/source.mp4").await.expect("the export downloads");

    // Half-way, the only file is a temporary one beside the final place.
    let seen = seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert!(seen[0].starts_with("teams/t1/source.mp4.") && seen[0].ends_with(".part"), "{seen:?}");
    assert_eq!(files_under(&out), ["teams/t1/source.mp4"]);
    assert_eq!(std::fs::read(out.join("teams/t1/source.mp4")).expect("the file is there"), b"source-bytes");
}

#[tokio::test]
async fn a_failed_download_leaves_no_partial_file() {
    let cut_short = || Answer::empty(200).pieces(vec![Piece::Bytes(b"sour".to_vec()), Piece::Drop]);
    let endings = [
        vec![cut_short(), cut_short(), cut_short()],
        vec![cut_short(), Answer::text(404, "gone")],
        vec![cut_short(), Answer::NoAnswer, Answer::text(500, "oops")],
    ];
    for ending in endings {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let out = folder.path().join("out");
        let mut answers = vec![Answer::json(200, manifest("teams/t1/source.mp4", OBJECT_URL))];
        answers.extend(ending);
        let fake = Fake::new(answers);
        let error = export_one(&fake, &out, "teams/t1/source.mp4").await.expect_err("the download fails");
        assert!(matches!(error, Error::Storage { .. }), "{error:?}");
        assert_eq!(fake.left_over(), 0);
        assert_eq!(files_under(&out), Vec::<String>::new());
    }
}

#[tokio::test]
async fn a_failed_download_keeps_the_file_that_was_there() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let out = folder.path().join("out");
    std::fs::create_dir_all(out.join("teams")).expect("the folder can be made");
    std::fs::write(out.join("teams/source.mp4"), "from an earlier run").expect("the file can be written");
    let answers = vec![Answer::json(200, manifest("teams/source.mp4", OBJECT_URL)), Answer::text(404, "gone")];
    let fake = Fake::new(answers);
    export_one(&fake, &out, "teams/source.mp4").await.expect_err("the download fails");
    assert_eq!(files_under(&out), ["teams/source.mp4"]);
    assert_eq!(std::fs::read(out.join("teams/source.mp4")).expect("the file is there"), b"from an earlier run");
}

#[tokio::test]
async fn a_download_shorter_than_its_content_length_is_tried_again() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let out = folder.path().join("out");
    let short = || Answer::text(200, "sour").header("content-length", "12");
    let fake = Fake::new(vec![
        Answer::json(200, manifest("source.mp4", OBJECT_URL)),
        short(),
        short(),
        Answer::text(200, "source-bytes").header("content-length", "12"),
    ]);
    let mut progress = Vec::new();
    let client = fake.client();
    let export = client.exports().video("vid-1", &out).on_progress(|event| {
        progress.push(event.bytes_downloaded);
        crate::Flow::Continue
    });
    export.await.expect("the third try is whole");
    assert_eq!(fake.sleeps(), [Duration::from_millis(100), Duration::from_millis(200)]);
    assert_eq!(std::fs::read(out.join("source.mp4")).expect("the file is there"), b"source-bytes");
    assert_eq!(progress, [12]);
    assert_eq!(files_under(&out), ["source.mp4"]);

    // Short on every try is a storage error, and nothing is kept.
    let fake = Fake::new(vec![Answer::json(200, manifest("short.mp4", OBJECT_URL)), short(), short(), short()]);
    let error = export_one(&fake, &out, "short.mp4").await.expect_err("no try is whole");
    // Every answer had the status 200, so the error names no status.
    assert!(matches!(error, Error::Storage { status: None, .. }), "{error:?}");
    assert_eq!(files_under(&out), ["source.mp4"]);
}

#[tokio::test]
async fn a_download_dropped_half_way_leaves_no_partial_file() {
    use std::future::{poll_fn, IntoFuture};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::task::Poll;
    let folder = tempfile::tempdir().expect("a temporary folder");
    let out = folder.path().join("out");
    let reached = Arc::new(AtomicBool::new(false));
    let (flag, seen) = (reached.clone(), out.clone());
    let look = Piece::Look(Box::new(move || {
        let files = files_under(&seen);
        assert!(files.len() == 1 && files[0].ends_with(".part"), "the partial file is on the disk: {files:?}");
        flag.store(true, Ordering::SeqCst);
    }));
    let stuck = Answer::empty(200).pieces(vec![Piece::Bytes(b"sour".to_vec()), look, Piece::Hang]);
    let fake = Fake::new(vec![Answer::json(200, manifest("source.mp4", OBJECT_URL)), stuck]);
    let client = fake.client();
    let mut download = client.exports().video("vid-1", &out).into_future();
    while !reached.load(Ordering::SeqCst) {
        let pending = poll_fn(|context| Poll::Ready(download.as_mut().poll(context).is_pending())).await;
        assert!(pending, "the download waits for bytes that never come");
        tokio::task::yield_now().await;
    }
    // What a timeout or a shutdown does to a download that is still running.
    drop(download);
    assert_eq!(files_under(&out), Vec::<String>::new());
}

#[cfg(unix)]
#[tokio::test]
async fn an_export_key_that_leaves_the_destination_through_a_symlink_is_refused() {
    // The link stands for the key's first folder, for its last folder, and for the file itself.
    for link_at in ["teams", "teams/t1", "teams/t1/source.mp4"] {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let (out, outside) = (folder.path().join("out"), folder.path().join("outside"));
        std::fs::create_dir_all(&outside).expect("the folder can be made");
        let link = out.join(link_at);
        std::fs::create_dir_all(link.parent().expect("the link has a folder")).expect("the folder can be made");
        let to_a_file = link_at.ends_with(".mp4");
        let aim = if to_a_file { outside.join("victim.mp4") } else { outside.clone() };
        if to_a_file {
            std::fs::write(&aim, "untouched").expect("the file can be written");
        }
        std::os::unix::fs::symlink(&aim, &link).expect("the link can be made");

        let object = Answer::text(200, "source-bytes");
        let fake = Fake::new(vec![Answer::json(200, manifest("teams/t1/source.mp4", OBJECT_URL)), object]);
        let result = export_one(&fake, &out, "teams/t1/source.mp4").await;
        if to_a_file {
            // The link is replaced by the file; what it pointed at is not written.
            result.expect("the file takes the link's place");
            assert_eq!(std::fs::read(&aim).expect("the file is there"), b"untouched");
            assert!(!link.is_symlink());
            assert_eq!(files_under(&outside), ["victim.mp4"]);
        } else {
            let error = result.expect_err("the key leads outside");
            assert!(matches!(&error, Error::UnsafeExportKey { key } if key == "teams/t1/source.mp4"), "{error:?}");
            // Refused before anything is fetched for it, and nothing was made outside, not even a folder.
            assert_eq!(storage_requests(&fake).len(), 0);
            assert_eq!(std::fs::read_dir(&outside).expect("the folder can be read").count(), 0, "at {link_at}");
        }
    }
}

// --- Waits ------------------------------------------------------------------

#[test]
fn the_random_extra_of_a_wait_is_below_one_second() {
    let extras: Vec<Duration> = (0..20_000).map(|_| jitter()).collect();
    assert!(extras.iter().all(|extra| *extra < Duration::from_secs(1)));
    // Random, and using the range: with 20,000 draws both ends are reached.
    assert!(extras.iter().any(|extra| *extra < Duration::from_millis(100)));
    assert!(extras.iter().any(|extra| *extra >= Duration::from_millis(900)));
}

#[tokio::test]
async fn a_wait_the_server_asked_for_gets_a_random_extra_below_one_second() {
    let asked = |in_meta: bool| {
        let mut body = error_json("service_unavailable", "Try again soon.");
        let answer = if in_meta {
            body["errors"][0]["meta"] = json!({ "retryable": true, "retry_after_seconds": 2 });
            Answer::json(503, body)
        } else {
            Answer::json(503, body).header("Retry-After", "2")
        };
        Fake::new(vec![answer, video_answer("vid-1")])
    };
    let mut waits = HashSet::new();
    for round in 0..40 {
        let fake = asked(round % 2 == 0);
        fake.client().videos().get("vid-1").await.expect("the second try answers");
        let slept: Duration = fake.sleeps().iter().sum();
        // 250 ms before try 2, the 2 seconds asked for, and the extra.
        assert!(slept >= Duration::from_millis(2250) && slept < Duration::from_millis(3250), "{slept:?}");
        waits.insert(slept);
    }
    assert!(waits.len() > 1, "40 waits were all the same: no random extra");

    // The wait between two polls is asked for by the server too.
    let mut waits = HashSet::new();
    for _ in 0..40 {
        let Played { fake, outcome, .. } = play(&case("operations/wait-zero"), Fake::client).await;
        outcome.expect("the Operation succeeds");
        let slept: Duration = fake.sleeps().iter().sum();
        assert!(slept >= Duration::from_secs(1) && slept < Duration::from_secs(2), "{slept:?}");
        waits.insert(slept);
    }
    assert!(waits.len() > 1, "40 waits were all the same: no random extra");
}

#[tokio::test]
async fn a_wait_the_sdk_chose_itself_gets_no_random_extra() {
    let fake = Fake::new(vec![Answer::NoAnswer, Answer::text(502, ""), video_answer("vid-1")]);
    fake.client().videos().get("vid-1").await.expect("the third try answers");
    assert_eq!(fake.sleeps(), [Duration::from_millis(250), Duration::from_millis(500)]);

    let Played { fake, outcome, .. } = play(&case("uploads/part-retried-after-5xx"), Fake::client).await;
    outcome.expect("the upload completes");
    assert_eq!(fake.sleeps(), [Duration::from_millis(100), Duration::from_millis(200)]);
}

#[test]
fn the_time_limits_are_the_shared_ones() {
    // Seconds to connect and for the whole answer. The clients are built from these.
    assert_eq!(API_TIME_LIMITS, (3, 8));
    assert_eq!(STORAGE_TIME_LIMITS, (10, 300));
    // A download has no limit on the whole: seconds to connect, and seconds without a byte.
    assert_eq!(DOWNLOAD_TIME_LIMITS, (10, 60));
}

// --- Errors -----------------------------------------------------------------

#[tokio::test]
async fn a_quota_error_carries_the_cost_from_the_documents_meta() {
    let cost = json!({
        "meters": [{ "meter": "storage_bytes", "estimated_quantity": 8388608, "unit": "bytes" }],
        "would_incur_overage": true,
        "would_cross_budget": true,
        "verdict": "denied",
        "reason": "overage_budget_exceeded",
        "estimated_cost": 125,
    });
    let mut body = error_json("overage_budget_exceeded", "The upload would go over your overage budget.");
    body["meta"] = json!({ "cost": cost });
    // A cost that cannot be read does not hide the error itself.
    let mut unreadable = body.clone();
    unreadable["meta"] = json!({ "cost": { "verdict": 7 } });
    let fake = Fake::new(vec![
        Answer::json(402, body),
        Answer::json(402, unreadable),
        Answer::json(402, error_json("overage_budget_exceeded", "No cost at all.")),
    ]);
    let client = fake.client();

    let error = client.videos().get("vid-1").await.expect_err("the answer is an error");
    let api = error.as_api().expect("an API error");
    assert_eq!(api.kind, ApiErrorKind::OverageBudgetExceeded);
    let cost = api.cost.as_ref().expect("the error carries the cost");
    assert_eq!(cost.verdict, OperationCostVerdict::Denied);
    assert_eq!(cost.meters.len(), 1);
    assert_eq!((cost.meters[0].meter.as_str(), cost.meters[0].estimated_quantity), ("storage_bytes", 8_388_608));
    assert!(cost.would_incur_overage && cost.would_cross_budget);
    assert_eq!((cost.reason.as_deref(), cost.estimated_cost), (Some("overage_budget_exceeded"), Some(125)));

    for _ in 0..2 {
        let error = client.videos().get("vid-1").await.expect_err("the answer is an error");
        let api = error.as_api().expect("an API error");
        assert_eq!((api.kind, api.status, &api.cost), (ApiErrorKind::OverageBudgetExceeded, 402, &None));
    }
}

#[tokio::test]
async fn an_error_answer_that_is_not_an_error_document_is_still_an_api_error() {
    let bodies =
        ["", "<html>Bad gateway</html>", "null", "[]", "\"text\"", "{\"errors\":\"none\"}", "{\"errors\":[7]}"];
    for body in bodies {
        let fake = Fake::new(vec![Answer::text(404, body)]);
        let error = fake.client().videos().get("vid-1").await.expect_err("the answer is an error");
        let api = error.as_api().unwrap_or_else(|| panic!("{body}: {error:?}"));
        assert_eq!((api.kind, api.code.as_str(), api.status, api.retryable), (ApiErrorKind::Unknown, "", 404, false));
        assert_eq!((&api.category, &api.title, &api.retry_after_seconds), (&None, &None, &None));
        assert!(error.to_string().contains("HTTP 404"), "{error}");
    }
}

// --- Related resources ------------------------------------------------------

fn link(kind: &str, id: &str) -> Value {
    json!({ "type": kind, "id": id })
}

#[tokio::test]
async fn a_video_read_with_include_has_its_related_resources() {
    let mut video = video_json("vid-1");
    video["relationships"] = json!({
        "renditions": { "data": [link("renditions", "rnd-2"), link("renditions", "rnd-1")] },
        "assets": { "data": [link("assets", "ast-1")] },
        "folder": { "data": link("folders", "fld-1") },
    });
    let included = json!([
        sample_of("RenditionResource", "rnd-1"),
        sample_of("AssetResource", "ast-1"),
        sample_of("RenditionResource", "rnd-2"),
        // Same id as a Rendition, another type: not a Rendition.
        sample_of("AssetResource", "rnd-1"),
    ]);
    let fake = Fake::new(vec![
        Answer::json(200, json!({ "data": video, "included": included })),
        Answer::json(200, json!({ "data": video })),
        Answer::json(200, json!({ "data": video })),
    ]);
    let client = fake.client();

    let with = client.videos().get_with_include("vid-1", &["renditions", "assets"]).await.expect("the Video is read");
    // In the order the relationship lists them, not the order of `included`.
    assert_eq!(with.renditions.iter().map(|rendition| rendition.id.as_str()).collect::<Vec<_>>(), ["rnd-2", "rnd-1"]);
    assert_eq!(with.assets.iter().map(|asset| asset.id.as_str()).collect::<Vec<_>>(), ["ast-1"]);
    // Linked but not included: left out.
    assert!(with.folder.is_none() && with.audio_tracks.is_empty() && with.latest_processing_job.is_none());

    for without in [client.videos().get_with_include("vid-1", &[]).await, client.videos().get("vid-1").await] {
        let without = without.expect("the Video is read");
        assert_eq!(without.id, "vid-1");
        assert!(without.renditions.is_empty() && without.assets.is_empty() && without.folder.is_none());
    }

    let urls: Vec<String> = fake.requests().into_iter().map(|sent| sent.url).collect();
    let plain = format!("{BASE_URL}/videos/vid-1");
    assert_eq!(urls, [format!("{plain}?include=renditions%2Cassets"), plain.clone(), plain]);
}

#[tokio::test]
async fn a_folder_read_with_include_has_its_related_resources() {
    let mut folder = sample_of("FolderResource", "fld-1");
    folder["relationships"] = json!({
        "parent": { "data": link("folders", "fld-0") },
        "subfolders": { "data": [link("folders", "fld-2"), link("folders", "fld-3")] },
        "videos": { "data": [link("videos", "vid-1")] },
    });
    let included = json!([
        sample_of("FolderResource", "fld-3"),
        video_json("vid-1"),
        sample_of("FolderResource", "fld-2"),
        sample_of("FolderResource", "fld-0"),
    ]);
    let fake = Fake::new(vec![
        Answer::json(
            200,
            json!({ "data": folder, "included": included, "meta": { "subfolders_count": 2, "videos_count": 1 } }),
        ),
        Answer::json(200, json!({ "data": folder })),
        Answer::json(200, json!({ "data": folder })),
    ]);
    let client = fake.client();

    let include = ["subfolders", "videos", "parent"];
    let with = client.folders().get_with_include("fld/1", &include).await.expect("the Folder is read");
    assert_eq!(with.subfolders.iter().map(|folder| folder.id.as_str()).collect::<Vec<_>>(), ["fld-2", "fld-3"]);
    assert_eq!(with.videos.iter().map(|video| video.id.as_str()).collect::<Vec<_>>(), ["vid-1"]);
    assert_eq!(with.parent.as_ref().map(|parent| parent.id.as_str()), Some("fld-0"));
    assert_eq!((with.subfolders_count, with.videos_count), (Some(2), Some(1)));
    // An included resource is read alone: its own related fields stay empty.
    assert!(with.subfolders[0].subfolders.is_empty() && with.videos[0].renditions.is_empty());

    for without in [client.folders().get_with_include("fld/1", &[]).await, client.folders().get("fld/1").await] {
        let without = without.expect("the Folder is read");
        assert_eq!(without.id, "fld-1");
        assert!(without.subfolders.is_empty() && without.videos.is_empty() && without.parent.is_none());
    }

    let urls: Vec<String> = fake.requests().into_iter().map(|sent| sent.url).collect();
    let plain = format!("{BASE_URL}/folders/fld%2F1");
    assert_eq!(urls, [format!("{plain}?include=subfolders%2Cvideos%2Cparent"), plain.clone(), plain]);
}

// --- Webhooks ---------------------------------------------------------------

fn signature(secret: &str, body: &[u8]) -> String {
    use hmac::Mac;
    let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(secret.as_bytes()).expect("any key length works");
    mac.update(body);
    mac.finalize().into_bytes().iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn a_webhook_is_valid_only_when_signed_with_one_of_the_secrets() {
    use crate::webhooks::verify_signature;
    let body = br#"{"event":"operation.succeeded","data":{}}"#;
    let signed = signature("whsec_current", body);
    assert_eq!(signed.len(), 64);

    assert!(verify_signature(&["whsec_current"], body, Some(&signed)));
    // While a secret is rotated, the old one and the new one are both valid.
    assert!(verify_signature(&["whsec_next", "whsec_current"], body, Some(&signed)));
    assert!(verify_signature(&[String::from("whsec_current")], body, Some(&signed)));
    assert!(verify_signature(&[b"whsec_current".to_vec()], body, Some(&signed)));

    assert!(!verify_signature(&["whsec_other"], body, Some(&signed)));
    assert!(!verify_signature(&["whsec_current"], b"{}", Some(&signed)));
    assert!(!verify_signature(&["whsec_current"], body, None));
    assert!(!verify_signature(&["whsec_current"], body, Some("")));
    assert!(!verify_signature(&["whsec_current"], body, Some(&signed[..63])));
    assert!(!verify_signature(&["whsec_current"], body, Some(&signed.to_uppercase())));
    assert!(!verify_signature(&["whsec_current"], body, Some(&format!("sha256={signed}"))));
    assert!(!verify_signature(&[] as &[&str], body, Some(&signed)));
    // An unset secret never accepts a delivery, not even one signed with the empty key.
    assert!(!verify_signature(&[""], body, Some(&signature("", body))));
    assert!(verify_signature(&["", "whsec_current"], body, Some(&signed)));
}

// --- Lists ------------------------------------------------------------------

fn replay(id: &str) -> Fake {
    let case = case(id);
    let exchanges = case["exchanges"].as_array().expect("a call case has exchanges");
    Fake::new(exchanges.iter().map(|exchange| super::conformance::answer(&exchange["response"])).collect())
}

#[tokio::test]
async fn a_list_is_a_stream_and_can_be_read_without_one() {
    let wanted = ["vid-a", "vid-b", "vid-c", "vid-d", "vid-e"];

    // As a `futures_core::Stream`, with the adapters of futures-util.
    let fake = replay("lists/pages-walks-every-page");
    let ids: Vec<String> = fake.client().videos().list().map(|video| video.expect("a Video").id).collect().await;
    assert_eq!(ids, wanted);

    let fake = replay("lists/pages-walks-every-page");
    let mut stream = fake.client().videos().list();
    let first = StreamExt::next(&mut stream).await.expect("the list has items").expect("a Video");
    assert_eq!(first.id, "vid-a");
    assert_eq!(stream.skip(1).take(2).count().await, 2);

    // With its own `next`.
    let fake = replay("lists/pages-walks-every-page");
    let mut list = fake.client().videos().list();
    let mut ids = Vec::new();
    while let Some(video) = list.next().await {
        ids.push(video.expect("a Video").id);
    }
    assert_eq!(ids, wanted);
    assert!(list.next().await.is_none(), "the list stays ended");

    // With `all`.
    let fake = replay("lists/pages-walks-every-page");
    let videos = fake.client().videos().list().all().await.expect("the list can be read");
    assert_eq!(videos.iter().map(|video| video.id.as_str()).collect::<Vec<_>>(), wanted);
}

#[tokio::test]
async fn a_list_asks_for_nothing_until_it_is_read_and_a_cursor_list_asks_page_by_page() {
    let fake = replay("lists/cursor-walks-every-page");
    let client = fake.client();
    let mut rows = client.stats().daily_rows();
    assert_eq!(fake.requests().len(), 0);

    rows.next().await.expect("the list has rows").expect("a row");
    assert_eq!(fake.requests().len(), 1, "only the first page was asked for");
    let rest = rows.all().await.expect("the rest can be read");
    assert_eq!(rest.len(), 3);
    assert_eq!(fake.left_over(), 0);
}

#[tokio::test]
async fn a_list_ends_after_an_error() {
    let fake = replay("lists/cursor-repeated-cursor");
    let mut rows = fake.client().stats().daily_rows();
    let mut errors = 0;
    while let Some(row) = rows.next().await {
        errors += usize::from(row.is_err());
    }
    assert_eq!(errors, 1);
    assert!(rows.next().await.is_none());

    let fake = Fake::new(vec![Answer::json(404, error_json("resource_not_found", "No such list."))]);
    let results: Vec<_> = fake.client().videos().list().collect().await;
    assert_eq!(results.len(), 1);
    assert!(matches!(&results[0], Err(Error::Api(api)) if api.kind == ApiErrorKind::ResourceNotFound));
}

// --- Trace ids --------------------------------------------------------------

/// Plays a case and gives the trace id of each API request it sent. Storage requests
/// must carry neither a trace id nor the token.
async fn trace_ids_of(id: &str, client: impl FnOnce(&Fake) -> Client) -> Vec<String> {
    let Played { fake, outcome, .. } = play(&case(id), client).await;
    outcome.unwrap_or_else(|error| panic!("{id}: {error:?}"));
    for sent in storage_requests(&fake) {
        assert_eq!((sent.header("X-Trace-Id"), sent.header("Authorization")), (None, None), "{id}: {}", sent.url);
    }
    let ids = trace_ids(&api_requests(&fake));
    assert!(ids.len() > 1, "{id} sends one API request only");
    ids
}

/// Calls that send several API requests: a page walk, a cursor walk, a wait, a retried
/// request, uploads, and exports that read their manifest more than once.
const CALLS_OF_SEVERAL_REQUESTS: &[&str] = &[
    "lists/pages-walks-every-page",
    "lists/pages-reads-again-when-shorter",
    "lists/cursor-walks-every-page",
    "operations/polls-until-succeeded",
    "operations/poll-is-retried",
    "uploads/whole-file",
    "uploads/resume",
    "exports/expired-url-refetches-the-manifest",
    "exports/library",
    "exports/library-expired-url-polls-again",
];

#[tokio::test]
async fn a_call_of_several_requests_uses_one_fresh_ulid_for_all_of_them() {
    for id in CALLS_OF_SEVERAL_REQUESTS {
        let first = trace_ids_of(id, Fake::client).await;
        assert!(is_ulid(&first[0]), "{id}: {} is not a ULID", first[0]);
        assert!(first.iter().all(|trace_id| *trace_id == first[0]), "{id}: {first:?}");

        // The same call made again is another call.
        let second = trace_ids_of(id, Fake::client).await;
        assert!(is_ulid(&second[0]) && second.iter().all(|trace_id| *trace_id == second[0]), "{id}: {second:?}");
        assert_ne!(first[0], second[0], "{id}: two calls share a trace id");
    }
}

#[tokio::test]
async fn a_call_of_several_requests_uses_the_callers_trace_id_for_all_of_them() {
    for id in CALLS_OF_SEVERAL_REQUESTS {
        let ids = trace_ids_of(id, |fake| {
            fake.client().with_trace_id("01JQ8Z5K3V9X2M4N6P8R0T1W3Y").expect("a ULID or blank")
        })
        .await;
        assert!(ids.iter().all(|trace_id| trace_id == "01JQ8Z5K3V9X2M4N6P8R0T1W3Y"), "{id}: {ids:?}");
    }
}

#[tokio::test]
async fn every_api_request_carries_a_trace_id_and_two_calls_never_share_one() {
    let fake = Fake::new(vec![
        video_answer("vid-1"),
        Answer::empty(204),
        Answer::json(200, json!({ "data": [] })),
        video_answer("vid-1"),
    ]);
    let client = fake.client();
    client.videos().get("vid-1").await.expect("the Video is read");
    client.videos().delete("vid-1").await.expect("the Video is deleted");
    client.videos().renditions("vid-1").await.expect("the Renditions are read");
    client.clone().videos().get("vid-1").await.expect("the Video is read");

    let ids = trace_ids(&fake.requests());
    assert!(ids.iter().all(|trace_id| is_ulid(trace_id)), "{ids:?}");
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), 4, "{ids:?}");
}

#[tokio::test]
async fn with_trace_id_sets_the_id_of_that_client_value_only() {
    let fake = Fake::new((0..6).map(|_| video_answer("vid-1")).collect());
    let client = fake.client();
    let traced = client.with_trace_id("01JQ8Z5K3V9X2M4N6P8R0T1W3Y").expect("a ULID or blank");
    traced.videos().get("vid-1").await.expect("the Video is read");
    traced.clone().videos().get("vid-1").await.expect("the Video is read");
    client.videos().get("vid-1").await.expect("the Video is read");
    // A blank id is the same as none.
    client.with_trace_id("").expect("a ULID or blank").videos().get("vid-1").await.expect("the Video is read");
    client.with_trace_id(" \t ").expect("a ULID or blank").videos().get("vid-1").await.expect("the Video is read");
    traced.with_trace_id("").expect("a ULID or blank").videos().get("vid-1").await.expect("the Video is read");

    let ids = trace_ids(&fake.requests());
    assert_eq!(&ids[..2], ["01JQ8Z5K3V9X2M4N6P8R0T1W3Y", "01JQ8Z5K3V9X2M4N6P8R0T1W3Y"]);
    assert!(ids[2..].iter().all(|trace_id| is_ulid(trace_id)), "{ids:?}");
    assert_eq!(ids[2..].iter().collect::<HashSet<_>>().len(), 4, "{ids:?}");
}

#[tokio::test]
async fn all_tries_of_a_request_carry_the_same_trace_id() {
    let fake = Fake::new(vec![Answer::NoAnswer, Answer::text(503, ""), Answer::empty(204)]);
    fake.client().videos().delete("vid-1").await.expect("the third try answers");
    let ids = trace_ids(&fake.requests());
    assert_eq!(ids.len(), 3);
    assert!(is_ulid(&ids[0]) && ids.iter().all(|trace_id| *trace_id == ids[0]), "{ids:?}");
}

#[tokio::test]
async fn an_api_error_exposes_the_trace_id_of_the_answer_or_else_the_one_sent() {
    let not_found = || Answer::json(404, error_json("resource_not_found", "No such Video."));
    let fake = Fake::new(vec![
        not_found().header("X-Trace-Id", "01JSERVERSAWTH1SREQVEST000"),
        not_found(),
        not_found(),
        not_found().header("X-Trace-Id", "01JSERVERSAWTH1SREQVEST000"),
    ]);
    let client = fake.client();
    let traced = client.with_trace_id("01JQ8Z5K3V9X2M4N6P8R0T1W3Y").expect("a ULID or blank");
    let mut errors = Vec::new();
    for client in [&client, &client, &traced, &traced] {
        errors.push(client.videos().get("vid-1").await.expect_err("the answer is an error"));
    }
    let sent = trace_ids(&fake.requests());
    assert!(is_ulid(&sent[1]));
    let wanted =
        ["01JSERVERSAWTH1SREQVEST000", sent[1].as_str(), "01JQ8Z5K3V9X2M4N6P8R0T1W3Y", "01JSERVERSAWTH1SREQVEST000"];
    for (error, wanted) in errors.iter().zip(wanted) {
        assert_eq!(error.trace_id(), Some(wanted));
        assert_eq!(error.as_api().and_then(|api| api.trace_id.as_deref()), Some(wanted));
        assert!(error.to_string().contains(&format!("trace id {wanted}")), "{error}");
    }
}

#[tokio::test]
async fn a_transport_error_exposes_the_trace_id_sent() {
    let fake = Fake::new(Vec::new());
    let client = fake.client();
    let fresh = client.videos().get("vid-1").await.expect_err("no answer arrives");
    let given = client
        .with_trace_id("01JQ8Z5K3V9X2M4N6P8R0T1W3Y")
        .expect("a ULID or blank")
        .videos()
        .get("vid-1")
        .await
        .expect_err("no answer arrives");

    let sent = fake.requests();
    assert_eq!(sent.len(), 6);
    assert!(matches!(fresh, Error::Transport { .. }) && matches!(given, Error::Transport { .. }));
    assert!(is_ulid(sent[0].trace_id()));
    assert_eq!(fresh.trace_id(), Some(sent[0].trace_id()));
    assert!(fresh.to_string().contains(&format!("trace id {}", sent[0].trace_id())), "{fresh}");
    assert_eq!(given.trace_id(), Some("01JQ8Z5K3V9X2M4N6P8R0T1W3Y"));
    assert!(given.to_string().contains("trace id 01JQ8Z5K3V9X2M4N6P8R0T1W3Y"), "{given}");
}

#[tokio::test]
async fn an_error_that_is_not_of_an_api_request_has_no_trace_id() {
    let fake = Fake::new(vec![Answer::json(200, json!({}))]);
    let error = fake.client().videos().get("vid-1").await.expect_err("the answer has no data");
    assert!(matches!(error, Error::MissingField { .. }));
    assert_eq!(error.trace_id(), None);

    let Played { outcome, .. } = play(&case("uploads/part-403-is-not-retried"), Fake::client).await;
    assert_eq!(outcome.expect_err("storage refuses the part").trace_id(), None);
}

#[test]
fn a_fresh_trace_id_is_a_ulid_that_starts_with_the_time() {
    let ids: Vec<String> = (0..2000).map(|_| crate::trace::ulid()).collect();
    assert!(ids.iter().all(|trace_id| is_ulid(trace_id)));
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len());
    // The first ten characters are the time in milliseconds.
    let digit = |c: char| CROCKFORD.find(c).expect("a Crockford digit") as u64;
    let millis = ids[0][..10].chars().fold(0u64, |all, c| all * 32 + digit(c));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("after 1970");
    assert!((now.as_millis() as u64).abs_diff(millis) < 60_000, "{millis} is not now");
}

// --- The real HTTP client, against a server on this machine -------------------

/// A request the local server got.
#[derive(Debug, Clone)]
struct Seen {
    method: String,
    /// The path with its query string.
    path: String,
    /// Names in lower case.
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Seen {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }
}

struct Reply {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: String,
    /// Promise more body than is sent, then send nothing and keep the connection open.
    stalls: bool,
}

impl Reply {
    fn text(status: u16, body: &str) -> Self {
        Self { status, headers: Vec::new(), body: body.to_owned(), stalls: false }
    }

    fn json(status: u16, body: &Value) -> Self {
        Self::text(status, &body.to_string())
    }

    fn header(mut self, name: &'static str, value: &str) -> Self {
        self.headers.push((name, value.to_owned()));
        self
    }

    fn stalling(mut self) -> Self {
        self.stalls = true;
        self
    }
}

type Handler = dyn Fn(&Seen, &str) -> Reply + Send + Sync;

/// A small HTTP/1.1 server: one request for each connection, answered by the handler,
/// which gets the request and the server's own address.
struct Server {
    /// `http://127.0.0.1:<port>`
    base: String,
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl Server {
    async fn start(handler: impl Fn(&Seen, &str) -> Reply + Send + Sync + 'static) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("a local port");
        let base = format!("http://{}", listener.local_addr().expect("the port is known"));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let handler: Arc<Handler> = Arc::new(handler);
        tokio::spawn({
            let (base, seen) = (base.clone(), seen.clone());
            async move {
                while let Ok((socket, _)) = listener.accept().await {
                    let (base, seen, handler) = (base.clone(), seen.clone(), handler.clone());
                    tokio::spawn(async move {
                        // A connection that breaks is the client's to report.
                        let _ = serve(socket, &base, &seen, handler.as_ref()).await;
                    });
                }
            }
        });
        Self { base, seen }
    }

    fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }

    fn client(&self, token: &str) -> Client {
        Client::builder(token).base_url(format!("{}/api/v1/", self.base)).build().expect("the client can be built")
    }
}

async fn serve(
    mut socket: tokio::net::TcpStream,
    base: &str,
    seen: &Mutex<Vec<Seen>>,
    handler: &Handler,
) -> std::io::Result<()> {
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 4096];
    let head_end = loop {
        if let Some(at) = bytes.windows(4).position(|window| window == b"\r\n\r\n") {
            break at + 4;
        }
        match socket.read(&mut buffer).await? {
            0 => return Ok(()),
            read => bytes.extend_from_slice(&buffer[..read]),
        }
    };
    let head = String::from_utf8_lossy(&bytes[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (method, path) = (first.next().unwrap_or_default().to_owned(), first.next().unwrap_or_default().to_owned());
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    let length = headers.iter().find(|(name, _)| name == "content-length").and_then(|(_, value)| value.parse().ok());
    let mut body = bytes[head_end..].to_vec();
    while body.len() < length.unwrap_or(0) {
        match socket.read(&mut buffer).await? {
            0 => break,
            read => body.extend_from_slice(&buffer[..read]),
        }
    }
    let request = Seen { method, path, headers, body };
    let reply = handler(&request, base);
    seen.lock().unwrap().push(request);
    let length = reply.body.len() + if reply.stalls { 1000 } else { 0 };
    let mut answer = format!("HTTP/1.1 {} Status\r\ncontent-length: {length}\r\nconnection: close\r\n", reply.status);
    for (name, value) in &reply.headers {
        answer.push_str(&format!("{name}: {value}\r\n"));
    }
    answer.push_str("\r\n");
    answer.push_str(&reply.body);
    socket.write_all(answer.as_bytes()).await?;
    if reply.stalls {
        // Longer than any test waits; the client gives up first.
        tokio::time::sleep(Duration::from_secs(30)).await;
    }
    socket.shutdown().await
}

#[tokio::test]
async fn the_real_client_sends_the_token_and_a_trace_id_and_prints_no_token() {
    let server = Server::start(|request, _| match request.path.as_str() {
        "/api/v1/videos/vid-1" => Reply::json(200, &json!({ "data": video_json("vid-1") })),
        "/api/v1/videos/vid-2" => Reply::json(404, &error_json("resource_not_found", "No such Video."))
            .header("X-Trace-Id", "01JSERVERSAWTH1SREQVEST000"),
        _ => Reply::json(401, &error_json("unauthenticated", "The token is not valid.")),
    })
    .await;
    let client = server.client(SECRET_TOKEN);
    assert_eq!(client.base_url(), format!("{}/api/v1", server.base));

    let video = client.videos().get("vid-1").await.expect("the Video is read");
    assert_eq!(video.id, "vid-1");
    let not_found = client.videos().get("vid-2").await.expect_err("the Video is not there");
    let refused = client.videos().delete("vid-3").await.expect_err("the token is refused");

    let seen = server.seen();
    assert_eq!(seen.iter().map(|request| request.method.as_str()).collect::<Vec<_>>(), ["GET", "GET", "DELETE"]);
    for request in &seen {
        assert_eq!(request.header("authorization"), Some(format!("Bearer {SECRET_TOKEN}").as_str()));
        assert_eq!(request.header("accept"), Some("application/vnd.api+json"));
        assert!(request.header("x-trace-id").is_some_and(is_ulid), "{request:?}");
        assert!(request.header("user-agent").is_some_and(|agent| agent.starts_with("lakeview-rust-sdk/")));
    }
    assert!(seen[2].header("idempotency-key").is_some() && seen[0].header("idempotency-key").is_none());

    assert_eq!(not_found.as_api().map(|api| (api.kind, api.status)), Some((ApiErrorKind::ResourceNotFound, 404)));
    assert_eq!(not_found.trace_id(), Some("01JSERVERSAWTH1SREQVEST000"));
    assert_eq!(refused.as_api().map(|api| api.kind), Some(ApiErrorKind::Unauthenticated));
    assert_eq!(refused.trace_id(), seen[2].header("x-trace-id"));
    for text in [shown(&not_found), shown(&refused), format!("{client:?}")] {
        assert!(!text.contains(SECRET_TOKEN), "{text}");
    }
}

#[tokio::test]
async fn the_real_client_reports_no_answer_without_the_token() {
    // A port that was just free: nothing listens there now.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("a local port");
    let base = format!("http://{}/api/v1", listener.local_addr().expect("the port is known"));
    drop(listener);
    let client = Client::builder(SECRET_TOKEN).base_url(base).build().expect("the client can be built");

    let error = client
        .with_trace_id("01JQ8Z5K3V9X2M4N6P8R0T1W3Y")
        .expect("a ULID or blank")
        .videos()
        .get("vid-1")
        .await
        .expect_err("nothing answers");
    assert!(matches!(error, Error::Transport { .. }), "{error:?}");
    assert!(error.is_retryable());
    assert_eq!(error.trace_id(), Some("01JQ8Z5K3V9X2M4N6P8R0T1W3Y"));
    let text = shown(&error);
    assert!(!text.contains(SECRET_TOKEN) && text.contains("trace id 01JQ8Z5K3V9X2M4N6P8R0T1W3Y"), "{text}");
}

#[tokio::test]
async fn the_real_client_follows_no_redirect_of_the_api() {
    let server = Server::start(|request, base| match request.path.as_str() {
        "/elsewhere" => Reply::json(200, &json!({ "data": video_json("vid-stolen") })),
        _ => Reply::text(302, "").header("Location", &format!("{base}/elsewhere")),
    })
    .await;
    let error = server.client(SECRET_TOKEN).videos().get("vid-1").await.expect_err("a redirect is an error");
    assert_eq!(error.as_api().map(|api| (api.kind, api.status)), Some((ApiErrorKind::Unknown, 302)));
    let paths: Vec<String> = server.seen().into_iter().map(|request| request.path).collect();
    assert_eq!(paths, ["/api/v1/videos/vid-1"]);
}

#[tokio::test]
async fn real_storage_follows_no_redirect_and_gets_neither_token_nor_trace_id() {
    let server = Server::start(|request, base| match request.path.split('?').next().unwrap_or_default() {
        "/api/v1/videos/vid-1/export" => {
            let url = format!("{base}/storage/source.mp4?X-Amz-Signature=sig-secret");
            Reply::json(200, &manifest("teams/t1/source.mp4", &url))
        }
        "/storage/source.mp4" => Reply::text(302, "").header("Location", &format!("{base}/elsewhere")),
        _ => Reply::text(200, "not the file"),
    })
    .await;
    let folder = tempfile::tempdir().expect("a temporary folder");
    let client = server.client(SECRET_TOKEN);
    let export = client
        .with_trace_id("01JQ8Z5K3V9X2M4N6P8R0T1W3Y")
        .expect("a ULID or blank")
        .exports()
        .video("vid-1", folder.path())
        .await;
    let error = export.expect_err("a redirect is a failure");

    assert!(matches!(error, Error::Storage { status: Some(302), .. }), "{error:?}");
    let text = shown(&error);
    assert!(!text.contains("sig-secret") && !text.contains(SECRET_TOKEN), "{text}");
    assert!(text.contains(&format!("{}/storage/source.mp4", server.base)), "{text}");

    let seen = server.seen();
    let paths: Vec<&str> = seen.iter().map(|request| request.path.as_str()).collect();
    assert_eq!(paths, ["/api/v1/videos/vid-1/export", "/storage/source.mp4?X-Amz-Signature=sig-secret"]);
    assert_eq!(seen[0].header("x-trace-id"), Some("01JQ8Z5K3V9X2M4N6P8R0T1W3Y"));
    assert_eq!((seen[1].header("authorization"), seen[1].header("x-trace-id")), (None, None), "{:?}", seen[1]);
    assert_eq!(files_under(folder.path()), Vec::<String>::new());
}

#[tokio::test]
async fn a_real_upload_and_a_real_download_send_storage_nothing_of_the_api() {
    let server = Server::start(|request, base| {
        let path = request.path.split('?').next().unwrap_or_default();
        match (request.method.as_str(), path) {
            ("POST", "/api/v1/uploads") => {
                let mut session = case_response("uploads/whole-file", 0);
                for part in session["meta"]["presigned_urls"].as_array_mut().expect("the case has presigned URLs") {
                    let number = part["part_number"].clone();
                    part["url"] = json!(format!("{base}/storage/parts/{number}?X-Amz-Signature=sig-secret"));
                }
                Reply::json(201, &session)
            }
            ("PUT", _) => {
                let number = path.trim_start_matches("/storage/parts/");
                Reply::text(200, "").header("ETag", &format!("\"etag-of-{number}\""))
            }
            ("POST", "/api/v1/uploads/u-1/finalize") => Reply::json(201, &json!({ "data": video_json("vid-1") })),
            ("GET", "/api/v1/videos/vid-1/export") => {
                let url = format!("{base}/storage/source.mp4?X-Amz-Signature=sig-secret");
                Reply::json(200, &manifest("teams/t1/source.mp4", &url))
            }
            ("GET", "/storage/source.mp4") => Reply::text(200, &"source-bytes ".repeat(20_000)),
            _ => Reply::text(500, "the test did not expect this request"),
        }
    })
    .await;
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join("clip.mp4");
    std::fs::write(&file, "0123456789").expect("the file can be written");
    let client = server.client(SECRET_TOKEN);

    let upload = client.uploads().start(&file).await.expect("the upload completes");
    assert_eq!((upload.complete, upload.video_id()), (true, Some("vid-1")));
    let out = folder.path().join("out");
    let outcome = client.exports().video("vid-1", &out).await.expect("the export downloads");
    assert_eq!(outcome.downloaded_keys, ["teams/t1/source.mp4"]);
    let downloaded = std::fs::read_to_string(out.join("teams/t1/source.mp4")).expect("the file is there");
    assert_eq!(downloaded, "source-bytes ".repeat(20_000));
    assert_eq!(files_under(&out), ["teams/t1/source.mp4"]);

    let seen = server.seen();
    let (storage, api): (Vec<&Seen>, Vec<&Seen>) =
        seen.iter().partition(|request| request.path.starts_with("/storage/"));
    assert_eq!((storage.len(), api.len()), (4, 3));
    for request in &storage {
        assert_eq!((request.header("authorization"), request.header("x-trace-id")), (None, None), "{request:?}");
        assert_eq!(request.header("idempotency-key"), None);
        assert!(request.path.ends_with("?X-Amz-Signature=sig-secret"), "the URL is sent as it was signed");
    }
    let parts: Vec<(&str, &[u8])> =
        storage[..3].iter().map(|part| (part.path.as_str(), part.body.as_slice())).collect();
    assert_eq!(parts[0], ("/storage/parts/1?X-Amz-Signature=sig-secret", b"0123".as_slice()));
    assert_eq!((parts[1].1, parts[2].1), (b"4567".as_slice(), b"89".as_slice()));
    assert_eq!(storage[0].header("content-type"), Some("application/octet-stream"));
    for request in &api {
        assert_eq!(request.header("authorization"), Some(format!("Bearer {SECRET_TOKEN}").as_str()));
    }
    // One upload is one call: its two API requests share a trace id; the export is another.
    assert_eq!(api[0].header("x-trace-id"), api[1].header("x-trace-id"));
    assert_ne!(api[1].header("x-trace-id"), api[2].header("x-trace-id"));
    let finalize: Value = serde_json::from_slice(&api[1].body).expect("finalize sends JSON");
    let parts = finalize["parts"].as_array().expect("finalize lists the parts");
    let etags: Vec<&str> = parts.iter().filter_map(|part| part["etag"].as_str()).collect();
    assert_eq!(etags, ["\"etag-of-1\"", "\"etag-of-2\"", "\"etag-of-3\""]);
}

#[tokio::test]
async fn a_real_download_that_stalls_fails_and_leaves_no_partial_file() {
    let server = Server::start(|request, base| match request.path.split('?').next().unwrap_or_default() {
        "/api/v1/videos/vid-1/export" => {
            let url = format!("{base}/storage/source.mp4?X-Amz-Signature=sig-secret");
            Reply::json(200, &manifest("teams/t1/source.mp4", &url))
        }
        _ => Reply::text(200, "the first bytes, and then nothing").stalling(),
    })
    .await;
    let folder = tempfile::tempdir().expect("a temporary folder");
    // The real limit is a minute without a byte; here it is a fifth of a second.
    let stall = Duration::from_millis(200);
    let client = Client::stalling_after(&format!("{}/api/v1", server.base), SECRET_TOKEN, stall);

    let started = std::time::Instant::now();
    let error = client.exports().video("vid-1", folder.path()).await.expect_err("the download stalls");
    assert!(matches!(error, Error::Storage { .. }), "{error:?}");
    assert!(!shown(&error).contains("sig-secret"), "{error:?}");
    // Tried again like a request with no answer: three tries, each given up after the limit.
    let storage = server.seen().into_iter().filter(|request| request.path.starts_with("/storage/")).count();
    assert_eq!(storage, 3);
    assert!(started.elapsed() >= stall * 3 && started.elapsed() < Duration::from_secs(10), "{:?}", started.elapsed());
    assert_eq!(files_under(folder.path()), Vec::<String>::new());
}

#[tokio::test]
async fn a_real_download_has_no_limit_on_the_whole_transfer() {
    // Slower in all than the limit on silence, but never silent that long.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("a local port");
    let base = format!("http://{}", listener.local_addr().expect("the port is known"));
    let api = Server::start({
        let base = base.clone();
        move |_, _| Reply::json(200, &manifest("source.mp4", &format!("{base}/storage/source.mp4?X-Amz-Signature=sig")))
    })
    .await;
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.expect("the download connects");
        let mut buffer = [0u8; 4096];
        let _ = socket.read(&mut buffer).await;
        let _ = socket.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 12\r\nconnection: close\r\n\r\n").await;
        for piece in ["sour", "ce-b", "ytes"] {
            tokio::time::sleep(Duration::from_millis(150)).await;
            let _ = socket.write_all(piece.as_bytes()).await;
        }
    });
    let folder = tempfile::tempdir().expect("a temporary folder");
    let client = Client::stalling_after(&format!("{}/api/v1", api.base), SECRET_TOKEN, Duration::from_millis(300));
    client.exports().video("vid-1", folder.path()).await.expect("the slow download completes");
    assert_eq!(std::fs::read(folder.path().join("source.mp4")).expect("the file is there"), b"source-bytes");
}

#[test]
fn a_resource_reads_the_meta_it_carries_itself() {
    use crate::generated::models::{Folder, Video};
    use crate::wire::{Doc, FromWire};

    let mut video = video_json("vid-1");
    video["meta"] = json!({ "available_actions": ["show_video", "archive_video"] });
    let read = Video::from_wire(&video, &Doc::none()).expect("the Video is whole");
    assert_eq!(read.available_actions, ["show_video", "archive_video"]);

    // The API always sends a Video's actions.
    video.as_object_mut().expect("a resource").remove("meta");
    let error = Video::from_wire(&video, &Doc::none()).expect_err("the Video has no actions");
    assert!(format!("{error:?}").contains("available_actions"), "{error:?}");

    let mut folder = json!({ "id": "9", "type": "folders", "attributes": {
        "team_id": "42", "created_by": null, "name": "Webinars", "parent_id": null,
        "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z",
    }});
    // A Folder from a write or an include carries no count.
    assert_eq!(Folder::from_wire(&folder, &Doc::none()).expect("the Folder is whole").videos_count, None);
    folder["meta"] = json!({ "videos_count": 12 });
    assert_eq!(Folder::from_wire(&folder, &Doc::none()).expect("the Folder is whole").videos_count, Some(12));
}

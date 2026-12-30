//! The rules no conformance case can show: what must never be printed, what storage
//! must never be sent, and how the real HTTP client behaves.

use super::conformance::{play, Played};
use super::spec::sample_of;
use super::{case, case_response, video_json, Answer, Fake, BASE_URL};
use crate::generated::models::{ExportManifest, ExportsManifestForVideoQueryTier, UploadSession};
use crate::http::{
    jitter, ApiResponse, BoxFuture, HttpRequest, HttpResponse, NoAnswer, Target, Transport, API_TIME_LIMITS,
    STORAGE_TIME_LIMITS,
};
use crate::params::{
    CreateExport, CreateImport, ExportsManifestForVideoQuery, FinalizeAudioTrackUpload, FinalizeAudioTrackUploadPart,
    FinalizeUploadSession, FinalizeUploadSessionPart, ReplaceVideoSource, ReplaceVideoSourcePart,
    RequestCaptionTranslation, UploadEventFile,
};
use crate::{ApiErrorKind, Client, Error, FilePart, PresignedUrl, Secret};
use futures_util::StreamExt;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// A token no other text of a test contains.
const SECRET_TOKEN: &str = "lv_live_s3cr3t-token-value";

fn error_json(code: &str, detail: &str) -> Value {
    json!({ "errors": [{ "status": "400", "code": code, "title": "Refused", "detail": detail }] })
}

fn video_answer(id: &str) -> Answer {
    Answer::json(200, json!({ "data": video_json(id) }))
}

/// Everything an error says about itself.
fn shown(error: &Error) -> String {
    format!("{error} {error:?}")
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
        format!("{:?}", client.videos()),
        format!("{:?}", client.uploads().start("clip.mp4", "video/mp4")),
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

    let mut export = sample_of("ExportManifestResource", "vid-1");
    export["attributes"]["objects"][0]["url"] = json!("https://storage.example.test/a/source.mp4?X-Amz-Signature=a1");
    let export = ApiResponse { status: 200, body: json!({ "data": export }) };
    let export: ExportManifest = export.one().expect("the manifest can be read");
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
fn a_test_account_does_not_print_its_token() {
    use crate::wire::{Doc, FromWire};
    let account = json!({
        "id": "ta-1",
        "type": "test-accounts",
        "attributes": {
            "token": SECRET_TOKEN,
            "expires_at": "2030-01-01T00:00:00Z",
            "claim_url": format!("https://app.example.test/claim/{SECRET_TOKEN}"),
            "mcp_url": "https://api.example.test/mcp",
            "claude_mcp_add": format!("claude mcp add lakeview --header 'Authorization: Bearer {SECRET_TOKEN}'"),
        },
    });
    let account = crate::models::TestAccount::from_wire(&account, &Doc::none()).expect("the test account is whole");
    assert!(account.claude_mcp_add.expose().contains(SECRET_TOKEN));
    assert!(!format!("{account:?}").contains(SECRET_TOKEN), "{account:?}");
}

#[test]
fn an_empty_list_in_a_query_is_not_sent() {
    use crate::models::VideosListQueryInclude;
    use crate::params::VideosListQuery;
    let query = VideosListQuery::new().tags(Vec::new()).include(vec![VideosListQueryInclude::Folder]);
    assert_eq!(query.to_query(), vec![("include".to_owned(), "folder".to_owned())]);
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
async fn an_event_file_goes_up_whole_on_every_try_with_more_time() {
    let file = json!({ "id": "file-1", "type": "event-files", "attributes": {
        "live_event_id": "event-1", "name": "slides.pdf", "size_bytes": 10, "guest_name": null,
        "is_shared": false, "shared_at": null, "opens_count": 0,
    } });
    let unchecked = json!({ "errors": [{
        "status": "503", "code": "event_file_check_unavailable", "meta": { "retryable": true },
    }] });
    let fake = Fake::new(vec![
        Answer::json(503, unchecked),
        Answer::json(201, json!({ "data": file })),
        Answer::json(200, json!({ "data": file })),
        Answer::json(200, json!({ "data": [file] })),
    ]);
    let client = fake.client();
    let pdf = UploadEventFile::new(FilePart::new("slides.pdf", "%PDF-1.4 a"));

    let added = client.live_events().add_file("event-1", &pdf).await.expect("the file is added");
    client.live_events().replace_file("event-1", &added.id, &pdf).await.expect("the file is replaced");
    client.live_events().files("event-1").await.expect("the files are listed");

    assert_eq!(added.name, "slides.pdf");
    let requests = fake.requests();
    let methods: Vec<&str> = requests.iter().map(|sent| sent.method.as_str()).collect();
    assert_eq!(methods, ["POST", "POST", "PUT", "GET"]);
    for sent in &requests[..3] {
        let body = String::from_utf8_lossy(sent.body.as_deref().expect("a body"));
        assert!(body.contains("name=\"file\"; filename=\"slides.pdf\"") && body.contains("%PDF-1.4 a"), "{body}");
        assert_eq!(sent.time_limit, Some(Duration::from_secs(300)));
    }
    assert_eq!(requests[3].time_limit, None);
}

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

#[test]
fn a_key_of_the_callers_own_that_cannot_be_sent_is_refused() {
    let client = Fake::new(vec![]).client();
    let too_long = "k".repeat(256);
    for key in ["", "  ", "a\nb", "clé", too_long.as_str()] {
        let refused = client.with_idempotency_key(key);
        assert!(matches!(refused, Err(Error::InvalidArgument(_))), "{key:?}");
    }
    assert!(client.with_idempotency_key("k".repeat(255)).is_ok());
}

#[tokio::test]
async fn start_reports_the_session_id_only_after_creation() {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), "0123456789").unwrap();
    let fake = Fake::new(vec![
        Answer::empty(403),
        Answer::json(201, case_response("uploads/whole-file", 0)),
        Answer::empty(403),
        Answer::json(201, case_response("uploads/whole-file", 0)),
        Answer::empty(200).header("ETag", "\"a\""),
        Answer::empty(200).header("ETag", "\"b\""),
        Answer::empty(200).header("ETag", "\"c\""),
        Answer::empty(403),
    ]);
    let client = fake.client();
    let start = || client.uploads().start(file.path(), "video/mp4");
    let (error, id) = start().send_with_session_id().await.expect_err("creation failed");
    assert!(matches!(error, Error::Api(_)));
    assert_eq!(id, None);

    let (error, id) = start().send_with_session_id().await.expect_err("storage refused the part");
    assert!(matches!(error, Error::Storage { status: Some(403), .. }));
    assert_eq!(id.as_deref(), Some("u-1"));

    let (error, id) = start().send_with_session_id().await.expect_err("finalization failed");
    assert!(matches!(error, Error::Api(_)));
    assert_eq!(id.as_deref(), Some("u-1"));
}

#[tokio::test]
async fn an_upload_takes_no_key_of_the_callers_own() {
    let fake = Fake::new(vec![]);
    let client = fake.client().with_idempotency_key("my-key").expect("the key can be sent");
    let failures = [
        client.uploads().start("Cargo.toml", "video/mp4").await.err(),
        client.uploads().resume("u-1", "Cargo.toml").await.err(),
        client.audio_tracks().upload("vid-1", "Cargo.toml", "audio/mpeg", 142).await.err(),
    ];
    for failure in failures {
        assert!(
            matches!(&failure, Some(Error::InvalidArgument(message)) if message.contains("one key")),
            "{failure:?}"
        );
    }
    assert!(fake.requests().is_empty(), "nothing is sent");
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
}

#[tokio::test]
async fn long_server_waits_are_slept_in_full_up_to_300_seconds() {
    let limited = Answer::json(429, error_json("rate_limited", "Try later.")).header("Retry-After", "45");
    let unavailable = |seconds: u64| {
        let mut error = error_json("service_unavailable", "Try later.");
        error["errors"][0]["meta"] = json!({ "retryable": true, "retry_after_seconds": seconds });
        Answer::json(503, error)
    };

    for (answer, seconds) in [(limited, 45), (unavailable(1000), 300), (unavailable(9_000_000_000), 300)] {
        let fake = Fake::new(vec![answer, video_answer("vid-1")]);
        fake.client().videos().get("vid-1").await.expect("the second try answers");
        let slept: Duration = fake.sleeps().iter().sum();
        let minimum = Duration::from_secs(seconds) + Duration::from_millis(250);
        assert!(
            slept >= minimum && slept < minimum + Duration::from_secs(1),
            "expected {seconds}s plus backoff and jitter, slept {slept:?}"
        );
    }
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

#[tokio::test]
async fn a_part_is_sent_under_storages_time_limits_and_an_api_request_under_the_apis() {
    let Played { fake, outcome, .. } = play(&case("uploads/whole-file"), Fake::client).await;
    outcome.expect("the upload completes");
    let targets: Vec<Target> = fake.requests().iter().map(|sent| sent.target).collect();
    assert_eq!(targets, [Target::Api, Target::Storage, Target::Storage, Target::Storage, Target::Api]);
}

/// An API that takes this long for every answer, so a request with less time gets none.
struct SlowApi {
    takes: Duration,
    answers: Fake,
}

impl Transport for SlowApi {
    fn send(&self, request: HttpRequest) -> BoxFuture<'_, Result<HttpResponse, NoAnswer>> {
        let limit = request.time_limit.unwrap_or(Duration::from_secs(API_TIME_LIMITS.1));
        let answer = self.answers.send(request);
        Box::pin(async move {
            if limit < self.takes {
                return Err(NoAnswer("operation timed out".to_owned()));
            }
            answer.await
        })
    }
}

#[tokio::test]
async fn writes_and_export_reads_have_thirty_seconds_per_try() {
    let fake = Fake::new((0..6).map(|_| Answer::json(404, json!({}))).collect());
    let client = fake.client();
    client.videos().delete("vid-1").await.expect_err("missing Video");
    client.exports().create(&CreateExport::new()).await.expect_err("export refused");
    client.exports().get("exp-1").await.expect_err("missing Export");
    client.exports().manifest_for_video("vid-1").await.expect_err("missing Video");

    let query = ExportsManifestForVideoQuery::new().tiers(vec![ExportsManifestForVideoQueryTier::Assets]);
    client.exports().manifest_for_video_with("vid-1", &query).await.expect_err("missing Video");
    client.videos().get("vid-1").await.expect_err("missing Video");

    let requests = fake.requests();
    assert_eq!(requests[5].time_limit, None);
    for sent in &requests[..5] {
        assert_eq!(sent.time_limit, Some(Duration::from_secs(30)), "{}", sent.url);
    }
}

#[tokio::test]
async fn finishing_an_upload_allows_more_time_than_reading_a_video() {
    // Lakeview may take 25 seconds to finalize a large upload.
    let fake = Fake::new((0..6).map(|_| video_answer("vid-1")).collect());
    let slow = SlowApi { takes: Duration::from_secs(26), answers: fake.clone() };
    let client = Client::over(BASE_URL, SECRET_TOKEN, Box::new(slow), Box::new(fake.clone()));

    let parts = vec![FinalizeUploadSessionPart::new(1, "\"a\"")];
    let video = client.uploads().finalize("u-1", &FinalizeUploadSession::new(parts)).await.expect("the Video");
    assert_eq!(video.id, "vid-1");
    // The answer is no Audio Track, so reading it may fail. That it arrived on the first try is the point.
    let parts = vec![FinalizeAudioTrackUploadPart::new(1, "\"a\"")];
    let track = client.audio_tracks().finalize_upload("vid-1", "u-2", &FinalizeAudioTrackUpload::new(parts, 9)).await;
    assert!(!matches!(track, Err(Error::Transport { .. })), "{track:?}");
    let source = ReplaceVideoSource::new("u-3", vec![ReplaceVideoSourcePart::new(1, "\"a\"")]);
    let operation = client.videos().replace_source("vid-1", &source).await;
    assert!(!matches!(operation, Err(Error::Transport { .. })), "{operation:?}");
    let other = client.videos().get("vid-1").await;
    assert!(matches!(other, Err(Error::Transport { .. })), "{other:?}");

    let paths: Vec<String> = fake.requests().iter().map(|sent| sent.url.replace(BASE_URL, "")).collect();
    let get = "/videos/vid-1";
    let track = "/videos/vid-1/audio-track-uploads/u-2/finalize";
    assert_eq!(paths, ["/uploads/u-1/finalize", track, "/videos/vid-1/replace-source", get, get, get]);
}

#[test]
fn the_time_limits_are_the_shared_ones() {
    // Seconds to connect and for the whole answer. The clients are built from these.
    assert_eq!(API_TIME_LIMITS, (3, 8));
    assert_eq!(STORAGE_TIME_LIMITS, (10, 300));
}

// --- Errors -----------------------------------------------------------------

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
async fn a_resource_has_the_related_resources_its_answer_includes() {
    let mut video = video_json("vid-1");
    video["relationships"] = json!({
        "renditions": { "data": [link("renditions", "rnd-2"), link("renditions", "rnd-1")] },
        "assets": { "data": [link("assets", "ast-1")] },
        "folder": { "data": link("folders", "fld-1") },
    });
    let mut folder = sample_of("FolderResource", "fld-1");
    folder["relationships"] = json!({
        "parent": { "data": link("folders", "fld-0") },
        "subfolders": { "data": [link("folders", "fld-2"), link("folders", "fld-3")] },
        "videos": { "data": [link("videos", "vid-1")] },
    });
    let with_video = json!([
        sample_of("RenditionResource", "rnd-1"),
        sample_of("AssetResource", "ast-1"),
        sample_of("RenditionResource", "rnd-2"),
        // Same id as a Rendition, another type: not a Rendition.
        sample_of("AssetResource", "rnd-1"),
    ]);
    let with_folder = json!([
        sample_of("FolderResource", "fld-3"),
        video,
        sample_of("FolderResource", "fld-2"),
        sample_of("FolderResource", "fld-0"),
    ]);
    let fake = Fake::new(vec![
        Answer::json(200, json!({ "data": video, "included": with_video })),
        Answer::json(200, json!({ "data": video })),
        Answer::json(200, json!({ "data": folder, "included": with_folder })),
        Answer::json(200, json!({ "data": folder })),
    ]);
    let client = fake.client();

    let with = client.videos().get("vid-1").await.expect("the Video is read");
    // In the order the relationship lists them, not the order of `included`.
    assert_eq!(with.renditions.iter().map(|rendition| rendition.id.as_str()).collect::<Vec<_>>(), ["rnd-2", "rnd-1"]);
    assert_eq!(with.assets.iter().map(|asset| asset.id.as_str()).collect::<Vec<_>>(), ["ast-1"]);
    // Linked but not included: left out.
    assert!(with.folder.is_none() && with.audio_tracks.is_empty() && with.latest_processing_job.is_none());
    let without = client.videos().get("vid-1").await.expect("the Video is read");
    assert_eq!(without.id, "vid-1");
    assert!(without.renditions.is_empty() && without.assets.is_empty() && without.folder.is_none());

    let with = client.folders().get("fld-1").await.expect("the Folder is read");
    assert_eq!(with.subfolders.iter().map(|folder| folder.id.as_str()).collect::<Vec<_>>(), ["fld-2", "fld-3"]);
    assert_eq!(with.videos.iter().map(|video| video.id.as_str()).collect::<Vec<_>>(), ["vid-1"]);
    assert_eq!(with.parent.as_ref().map(|parent| parent.id.as_str()), Some("fld-0"));
    // An included resource is read alone: its own related fields stay empty.
    assert!(with.subfolders[0].subfolders.is_empty() && with.videos[0].renditions.is_empty());
    let without = client.folders().get("fld-1").await.expect("the Folder is read");
    assert_eq!(without.id, "fld-1");
    assert!(without.subfolders.is_empty() && without.videos.is_empty() && without.parent.is_none());
}

#[tokio::test]
async fn a_listed_video_reads_its_search_markup_by_the_schema_org_keys() {
    let mut video = video_json("vid-1");
    video["attributes"]["search_listing"] = json!(true);
    video["attributes"]["search_markup"] = json!({
        "video_object": {
            "@context": "https://schema.org",
            "@type": "VideoObject",
            "name": "Intro",
            "thumbnailUrl": "https://cdn.example.test/poster.jpg",
            "uploadDate": "2026-01-01T00:00:00Z",
            "embedUrl": "https://example.test/embed/vid-1",
            "contentUrl": "https://example.test/search/vid-1.m3u8",
        },
        "key_moments": [{ "name": "Start", "start_offset": 0, "end_offset": 30 }],
    });
    let fake = Fake::new(vec![Answer::json(200, json!({ "data": video }))]);

    let video = fake.client().videos().get("vid-1").await.expect("the Video is read");
    assert!(video.search_listing);
    let markup = video.search_markup.expect("a listed Video has its markup");
    let object = &markup.video_object;
    assert_eq!((object.context.as_str(), object.r#type.as_str()), ("https://schema.org", "VideoObject"));
    assert_eq!(object.content_url, "https://example.test/search/vid-1.m3u8");
    assert!(object.description.is_none() && object.duration.is_none());
    let moments: Vec<_> = markup
        .key_moments
        .iter()
        .map(|moment| (moment.name.as_str(), moment.start_offset, moment.end_offset))
        .collect();
    assert_eq!(moments, [("Start", 0, 30)]);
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

#[test]
fn a_timestamped_webhook_is_valid_only_while_it_is_fresh() {
    use crate::webhooks::{verify, Check};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    let body = br#"{"event":"operation.succeeded","data":{}}"#;
    let body_only = signature("whsec_current", body);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("the clock is past 1970").as_secs();
    let sent_at = |time: u64| {
        let signed = [time.to_string().as_bytes(), b".", body.as_slice()].concat();
        format!("t={time},v1={}", signature("whsec_current", &signed))
    };

    // The system clock and the 5 minutes are the defaults.
    assert!(verify(&["whsec_current"], body, None, Some(&sent_at(now)), &Check::default()));
    assert!(!verify(&["whsec_current"], body, Some(&body_only), Some(&sent_at(now - 360)), &Check::default()));
    assert!(!verify(&["whsec_current"], body, Some(&body_only), Some(&sent_at(now + 360)), &Check::default()));
    let ten_minutes = Check::default().tolerance(Duration::from_secs(600));
    assert!(verify(&["whsec_current"], body, None, Some(&sent_at(now - 360)), &ten_minutes));

    // A good body-only signature does not save a delivery whose timestamped one is bad.
    assert!(!verify(
        &["whsec_other"],
        body,
        Some(&signature("whsec_other", body)),
        Some(&sent_at(now)),
        &Check::default()
    ));
    assert!(!verify(&["whsec_current"], body, Some(&body_only), Some(""), &Check::default()));
}

#[test]
fn require_timestamp_rejects_body_only_webhooks_after_allow_missing_timestamp() {
    use crate::webhooks::{verify, Check};

    let body = br#"{"event":"operation.succeeded","data":{}}"#;
    let body_only = signature("whsec_current", body);
    #[allow(deprecated)]
    let check = Check::default().allow_missing_timestamp().require_timestamp();
    assert!(!verify(&["whsec_current"], body, Some(&body_only), None, &check));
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

#[tokio::test]
async fn an_api_error_carries_the_trace_id_of_its_answer_and_the_sdk_sends_none() {
    let not_found = || Answer::json(404, error_json("resource_not_found", "No such Video."));
    let fake = Fake::new(vec![
        not_found().header("X-Trace-Id", "01JSERVERSAWTH1SREQVEST000"),
        not_found(),
        Answer::json(200, json!({})),
    ]);
    let client = fake.client();

    let traced = client.videos().get("vid-1").await.expect_err("the answer is an error");
    assert_eq!(traced.trace_id(), Some("01JSERVERSAWTH1SREQVEST000"));
    assert_eq!(traced.as_api().and_then(|api| api.trace_id.as_deref()), Some("01JSERVERSAWTH1SREQVEST000"));
    assert!(traced.to_string().contains("trace id 01JSERVERSAWTH1SREQVEST000"), "{traced}");

    let untraced = client.videos().get("vid-1").await.expect_err("the answer is an error");
    assert_eq!((untraced.trace_id(), untraced.as_api().map(|api| api.trace_id.is_none())), (None, Some(true)));
    assert!(!untraced.to_string().contains("trace id"), "{untraced}");

    // An error that is no answer of the API has none.
    let no_data = client.videos().get("vid-1").await.expect_err("the answer has no data");
    assert!(matches!(no_data, Error::MissingField { .. }));
    assert_eq!(no_data.trace_id(), None);
    let Played { outcome, .. } = play(&case("uploads/part-403-is-not-retried"), Fake::client).await;
    assert_eq!(outcome.expect_err("storage refuses the part").trace_id(), None);

    for sent in fake.requests() {
        assert_eq!(sent.header("X-Trace-Id"), None, "{}", sent.url);
    }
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
}

impl Reply {
    fn text(status: u16, body: &str) -> Self {
        Self { status, headers: Vec::new(), body: body.to_owned() }
    }

    fn json(status: u16, body: &Value) -> Self {
        Self::text(status, &body.to_string())
    }

    fn header(mut self, name: &'static str, value: &str) -> Self {
        self.headers.push((name, value.to_owned()));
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
    let length = reply.body.len();
    let mut answer = format!("HTTP/1.1 {} Status\r\ncontent-length: {length}\r\nconnection: close\r\n", reply.status);
    for (name, value) in &reply.headers {
        answer.push_str(&format!("{name}: {value}\r\n"));
    }
    answer.push_str("\r\n");
    answer.push_str(&reply.body);
    socket.write_all(answer.as_bytes()).await?;
    socket.shutdown().await
}

#[tokio::test]
async fn the_real_client_sends_the_token_and_no_trace_id_and_prints_no_token() {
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
        assert_eq!(request.header("x-trace-id"), None, "{request:?}");
        assert!(request.header("user-agent").is_some_and(|agent| agent.starts_with("lakeview-rust-sdk/")));
    }
    assert!(seen[2].header("idempotency-key").is_some() && seen[0].header("idempotency-key").is_none());

    assert_eq!(not_found.as_api().map(|api| (api.kind, api.status)), Some((ApiErrorKind::ResourceNotFound, 404)));
    assert_eq!(not_found.trace_id(), Some("01JSERVERSAWTH1SREQVEST000"));
    assert_eq!(refused.as_api().map(|api| api.kind), Some(ApiErrorKind::Unauthenticated));
    assert_eq!(refused.trace_id(), None);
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

    let error = client.videos().get("vid-1").await.expect_err("nothing answers");
    assert!(matches!(error, Error::Transport { .. }), "{error:?}");
    assert!(error.is_retryable());
    let text = shown(&error);
    assert!(!text.contains(SECRET_TOKEN), "{text}");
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

/// The Upload Session of the conformance cases, its parts at this server's own storage paths.
fn session_at(base: &str) -> Value {
    let mut session = case_response("uploads/whole-file", 0);
    let parts = session["data"]["attributes"]["presigned_urls"].as_array_mut().expect("the case has presigned URLs");
    for part in parts {
        let number = part["part_number"].clone();
        part["url"] = json!(format!("{base}/storage/parts/{number}?X-Amz-Signature=sig-secret"));
    }
    session
}

#[tokio::test]
async fn real_storage_follows_no_redirect_and_gets_no_token() {
    let server = Server::start(|request, base| match request.path.split('?').next().unwrap_or_default() {
        "/api/v1/uploads" => Reply::json(201, &session_at(base)),
        "/storage/parts/1" => Reply::text(302, "").header("Location", &format!("{base}/elsewhere")),
        _ => Reply::text(200, "").header("ETag", "\"etag-from-elsewhere\""),
    })
    .await;
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join("clip.mp4");
    std::fs::write(&file, "0123456789").expect("the file can be written");
    let upload = server.client(SECRET_TOKEN).uploads().start(&file, "video/mp4").await;
    let error = upload.expect_err("a redirect is a failure");

    assert!(matches!(error, Error::Storage { status: Some(302), .. }), "{error:?}");
    let text = shown(&error);
    assert!(!text.contains("sig-secret") && !text.contains(SECRET_TOKEN), "{text}");
    assert!(text.contains(&format!("{}/storage/parts/1", server.base)), "{text}");

    let seen = server.seen();
    let paths: Vec<&str> = seen.iter().map(|request| request.path.as_str()).collect();
    assert_eq!(paths, ["/api/v1/uploads", "/storage/parts/1?X-Amz-Signature=sig-secret"]);
    assert_eq!(seen[1].header("authorization"), None, "{:?}", seen[1]);
}

#[tokio::test]
async fn a_real_upload_sends_storage_nothing_of_the_api() {
    let server = Server::start(|request, base| {
        let path = request.path.split('?').next().unwrap_or_default();
        match (request.method.as_str(), path) {
            ("POST", "/api/v1/uploads") => Reply::json(201, &session_at(base)),
            ("PUT", _) => {
                let number = path.trim_start_matches("/storage/parts/");
                Reply::text(200, "").header("ETag", &format!("\"etag-of-{number}\""))
            }
            ("POST", "/api/v1/uploads/u-1/finalize") => Reply::json(201, &json!({ "data": video_json("vid-1") })),
            _ => Reply::text(500, "the test did not expect this request"),
        }
    })
    .await;
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join("clip.mp4");
    std::fs::write(&file, "0123456789").expect("the file can be written");
    let client = server.client(SECRET_TOKEN);

    let upload = client.uploads().start(&file, "video/mp4").await.expect("the upload completes");
    assert_eq!((upload.session_id.as_str(), upload.video.id.as_str()), ("u-1", "vid-1"));

    let seen = server.seen();
    let (storage, api): (Vec<&Seen>, Vec<&Seen>) =
        seen.iter().partition(|request| request.path.starts_with("/storage/"));
    assert_eq!((storage.len(), api.len()), (3, 2));
    for request in &storage {
        assert_eq!(request.header("authorization"), None, "{request:?}");
        assert_eq!(request.header("idempotency-key"), None);
        assert!(request.path.ends_with("?X-Amz-Signature=sig-secret"), "the URL is sent as it was signed");
    }
    let parts: Vec<(&str, &[u8])> = storage.iter().map(|part| (part.path.as_str(), part.body.as_slice())).collect();
    assert_eq!(parts[0], ("/storage/parts/1?X-Amz-Signature=sig-secret", b"0123".as_slice()));
    assert_eq!((parts[1].1, parts[2].1), (b"4567".as_slice(), b"89".as_slice()));
    assert_eq!(storage[0].header("content-type"), Some("application/octet-stream"));
    for request in &api {
        assert_eq!(request.header("authorization"), Some(format!("Bearer {SECRET_TOKEN}").as_str()));
    }
    let finalize: Value = serde_json::from_slice(&api[1].body).expect("finalize sends JSON");
    let parts = finalize["parts"].as_array().expect("finalize lists the parts");
    let etags: Vec<&str> = parts.iter().filter_map(|part| part["etag"].as_str()).collect();
    assert_eq!(etags, ["\"etag-of-1\"", "\"etag-of-2\"", "\"etag-of-3\""]);
}

#[tokio::test]
async fn updating_a_video_returns_it_even_when_the_answer_leaves_out_fields() {
    let fake = Fake::new(vec![Answer::json(
        200,
        json!({ "data": {
            "id": "vid-1", "type": "videos", "attributes": { "title": "Launch" }
        }}),
    )]);
    let changes = crate::params::VideoMetadata::new("Launch", vec![]);
    let video = fake.client().videos().update("vid-1", &changes).await.expect("the write succeeded");
    assert_eq!(video.id, "vid-1");
    assert_eq!(video.title, "Launch");
    assert!(!video.search_listing);
    assert_eq!(video.status, crate::models::VideoStatus::Unknown(String::new()));
    assert!(video.available_actions.is_empty());
}

#[tokio::test]
async fn a_manifest_without_skipped_has_no_skipped_videos() {
    let fake = Fake::new(vec![Answer::json(
        200,
        json!({ "data": {
            "id": "vid-1", "type": "export-manifests", "attributes": { "counts": null }
        }}),
    )]);
    let manifest = fake.client().exports().manifest_for_video("vid-1").await.expect("the manifest can be read");
    assert_eq!(manifest.id, "vid-1");
    assert!(manifest.skipped.is_empty());
    assert_eq!(manifest.counts.videos, 0);
}

#[tokio::test]
async fn a_video_answer_needs_data_and_an_id() {
    for (field, body) in [("data", json!({})), ("id", json!({ "data": { "type": "videos" } }))] {
        let fake = Fake::new(vec![Answer::json(200, body)]);
        let error = fake.client().videos().get("vid-1").await.expect_err("the answer is incomplete");
        assert!(matches!(&error, Error::MissingField { field: name, status: 200, .. } if name == field), "{error:?}");
    }
}

#[test]
fn a_resource_reads_the_meta_it_carries_itself() {
    use crate::generated::models::{Folder, Video};
    use crate::wire::{Doc, FromWire};

    let mut video = video_json("vid-1");
    video["meta"] = json!({ "available_actions": ["show_video", "archive_video"] });
    let read = Video::from_wire(&video, &Doc::none()).expect("the Video is whole");
    assert_eq!(read.available_actions, ["show_video", "archive_video"]);

    let mut folder = json!({ "id": "9", "type": "folders", "attributes": {
        "team_id": "42", "created_by": null, "name": "Webinars", "parent_id": null,
        "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z",
    }});
    // A Folder from a write or an include carries no count.
    assert_eq!(Folder::from_wire(&folder, &Doc::none()).expect("the Folder is whole").videos_count, None);
    folder["meta"] = json!({ "videos_count": 12 });
    assert_eq!(Folder::from_wire(&folder, &Doc::none()).expect("the Folder is whole").videos_count, Some(12));
}

#[tokio::test]
async fn a_dry_run_sends_the_calls_own_request_marked_as_one_and_reads_the_cost() {
    let cost = sample_of("CostEstimateResource", "est-1");
    let fake = Fake::new(vec![Answer::json(200, json!({ "data": cost }))]);

    let estimate = fake.client().videos().reprocess_dry_run("vid-1").await.expect("the dry run answers");

    assert_eq!(estimate.id, "est-1");
    let sent = fake.requests();
    assert_eq!(sent.len(), 1);
    assert_eq!(
        (sent[0].method.as_str(), sent[0].url.as_str()),
        ("POST", &*format!("{BASE_URL}/videos/vid-1/reprocess"))
    );
    assert_eq!(sent[0].header("Prefer"), Some("dry-run"));
}

#[tokio::test]
async fn a_write_that_answers_with_a_list_is_sent_once_and_returns_every_record() {
    let rows = [sample_of("CaptionTranslationResource", "cap-1"), sample_of("CaptionTranslationResource", "cap-2")];
    let fake = Fake::new(vec![Answer::json(202, json!({ "data": rows }))]);
    let body = RequestCaptionTranslation::new(vec!["de".to_owned(), "fr".to_owned()]);

    let translations =
        fake.client().videos().request_caption_translations("vid-1", &body).await.expect("the call answers");

    let ids: Vec<&str> = translations.iter().map(|translation| translation.id.as_str()).collect();
    assert_eq!(ids, ["cap-1", "cap-2"]);
    let sent = fake.requests();
    assert_eq!(sent.len(), 1, "a write is never asked for a second page");
    assert_eq!(sent[0].method, "POST");
    assert_eq!(sent[0].header("Prefer"), None);
}

#[test]
fn a_request_field_marked_secret_stays_out_of_debug_output_and_is_sent_whole() {
    use crate::wire::ToWire;

    let address = "https://media.example.test/talk.mp4?signature=do-not-print";
    let import = CreateImport::new(Secret::new(address));

    assert!(!format!("{import:?}").contains("do-not-print"), "{import:?}");
    assert_eq!(import.to_wire()["url"], address);
}

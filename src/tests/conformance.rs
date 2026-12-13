//! Plays every case of conformance/cases against the SDK, as conformance/README.md says.

use super::{load_cases, same_json, Answer, Event, Fake, Sent};
use crate::params::AddLiveEventRegistration;
use crate::{ApiErrorKind, Client, Error, Flow};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// How many cases the hub has. A copy with more or fewer is a runner that is out of step.
const TOTAL: usize = 206;

/// Cases this runner believes are wrong, each with the reason. They are still played
/// and still fail: only the hub can settle them.
const DISPUTED: &[(&str, &str)] = &[];

/// The kind a case names for each error a caller can get.
fn kind_of(error: &Error) -> &'static str {
    match error {
        Error::Api(api) => api_kind(api.kind),
        Error::MissingField { .. } => "missing_field",
        Error::InvalidField { .. } => "invalid_field",
        Error::ListPaging { .. } => "list_paging",
        Error::Transport { .. } => "transport",
        Error::OperationFailed { .. } => "operation_failed",
        Error::OperationTimedOut { .. } => "operation_timed_out",
        Error::UnexpectedOperationStatus { .. } => "unexpected_operation_status",
        Error::Storage { .. } => "storage",
        Error::UnsafeExportKey { .. } => "unsafe_export_key",
        Error::ExportManifestMissing => "export_manifest_missing",
        Error::ExportKeyDropped { .. } => "export_key_dropped",
        Error::InvalidArgument(_) => "invalid_argument",
        Error::Io(_) => "io",
    }
}

fn api_kind(kind: ApiErrorKind) -> &'static str {
    match kind {
        ApiErrorKind::ValidationFailed => "validation_failed",
        ApiErrorKind::ResourceNotFound => "resource_not_found",
        ApiErrorKind::MethodNotAllowed => "method_not_allowed",
        ApiErrorKind::IdempotencyKeyReused => "idempotency_key_reused",
        ApiErrorKind::IdempotencyConflictInFlight => "idempotency_conflict_in_flight",
        ApiErrorKind::LiveStreamStateConflict => "live_stream_state_conflict",
        ApiErrorKind::Conflict => "conflict",
        ApiErrorKind::RequestRejected => "request_rejected",
        ApiErrorKind::Forbidden => "forbidden",
        ApiErrorKind::MissingAbility => "missing_ability",
        ApiErrorKind::TeamBlocked => "team_blocked",
        ApiErrorKind::Unauthenticated => "unauthenticated",
        ApiErrorKind::RateLimited => "rate_limited",
        ApiErrorKind::StorageQuotaExceeded => "storage_quota_exceeded",
        ApiErrorKind::FeatureNotOnPlan => "feature_not_on_plan",
        ApiErrorKind::AllowanceExceeded => "allowance_exceeded",
        ApiErrorKind::OverageBudgetExceeded => "overage_budget_exceeded",
        ApiErrorKind::LiveAllowanceExhausted => "live_allowance_exhausted",
        ApiErrorKind::LiveConcurrencyLimitReached => "live_concurrency_limit_reached",
        ApiErrorKind::ProviderBudgetExhausted => "provider_budget_exhausted",
        ApiErrorKind::LiveCapacityUnavailable => "live_capacity_unavailable",
        ApiErrorKind::LiveDisabled => "live_disabled",
        ApiErrorKind::LiveBridgeDispatchFailed => "live_bridge_dispatch_failed",
        ApiErrorKind::ServiceUnavailable => "service_unavailable",
        ApiErrorKind::ServerError => "server_error",
        ApiErrorKind::Unknown => "unknown",
    }
}

/// Every value of an error that a case may ask for, by the case's key.
fn error_values(error: &Error) -> Value {
    let mut values = match error {
        Error::Api(api) => json!({
            "code": api.code,
            "status": api.status,
            "category": api.category.as_ref().map(|category| category.as_str()),
            "title": api.title,
            "detail": api.detail,
            "remediation": api.remediation,
            "retry_after_seconds": api.retry_after_seconds,
            "docs_url": api.docs_url,
        }),
        Error::MissingField { field, status } | Error::InvalidField { field, status } => {
            json!({ "field": field, "status": status })
        }
        Error::OperationFailed { operation_id, operation_type, status, error_class, error_reason } => json!({
            "operation_id": operation_id,
            "operation_type": operation_type,
            "status": status,
            "error_class": error_class,
            "error_reason": error_reason,
        }),
        Error::OperationTimedOut { operation_id, last_status, max_polls } => {
            json!({ "operation_id": operation_id, "last_status": last_status, "max_polls": max_polls })
        }
        Error::UnexpectedOperationStatus { operation_id, status } => {
            json!({ "operation_id": operation_id, "status": status })
        }
        Error::Storage { status, .. } => json!({ "status": status }),
        Error::ListPaging { .. }
        | Error::Transport { .. }
        | Error::UnsafeExportKey { .. }
        | Error::ExportManifestMissing
        | Error::ExportKeyDropped { .. }
        | Error::InvalidArgument(_)
        | Error::Io(_) => json!({}),
    };
    values["kind"] = json!(kind_of(error));
    values["retryable"] = json!(error.is_retryable());
    values
}

fn text<'a>(value: &'a Value, what: &str) -> &'a str {
    value.as_str().unwrap_or_else(|| panic!("the case has no string `{what}`"))
}

/// Decodes one part of a query string, as a server reads it.
fn decode(part: &str) -> String {
    let bytes = part.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = bytes.get(at + 1..at + 3).and_then(|hex| std::str::from_utf8(hex).ok());
        match (bytes[at], hex.and_then(|hex| u8::from_str_radix(hex, 16).ok())) {
            (b'%', Some(byte)) => {
                out.push(byte);
                at += 3;
            }
            (b'+', _) => {
                out.push(b' ');
                at += 1;
            }
            (byte, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn split_url(url: &str) -> (&str, Value) {
    let (plain, query) = url.split_once('?').unwrap_or((url, ""));
    let mut decoded = Map::new();
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        decoded.insert(decode(name), Value::String(decode(value)));
    }
    (plain, Value::Object(decoded))
}

/// The answer a case gives to one request.
pub(super) fn answer(response: &Value) -> Answer {
    if response.get("network_error") == Some(&Value::Bool(true)) {
        return Answer::NoAnswer;
    }
    let status = response["status"].as_u64().expect("a response has a status") as u16;
    let body = match (response.get("json"), response.get("text")) {
        (Some(json), _) => json.to_string(),
        (None, Some(text)) => text.as_str().expect("`text` is a string").to_owned(),
        (None, None) => String::new(),
    };
    // A real server says how long its body is.
    let mut answer = Answer::text(status, &body).header("content-length", &body.len().to_string());
    for (name, value) in response.get("headers").and_then(Value::as_object).into_iter().flatten() {
        answer = answer.header(name, text(value, "response header"));
    }
    answer
}

/// Compares one request with the exchange it should be. `keys` maps each
/// idempotency label of the case to the header value first seen for it.
fn check_request(sent: &Sent, expected: &Value, keys: &mut HashMap<String, String>, differences: &mut Vec<String>) {
    let mut differ = |what: String| differences.push(what);
    if sent.method != text(&expected["method"], "method") {
        differ(format!("method is {}, not {}", sent.method, expected["method"]));
    }
    let (url, query) = split_url(&sent.url);
    if url != text(&expected["url"], "url") {
        differ(format!("url is {url}, not {}", expected["url"]));
    }
    if let Some(wanted) = expected.get("query") {
        if &query != wanted {
            differ(format!("query is {query}, not {wanted}"));
        }
    }
    for (name, wanted) in expected.get("headers").and_then(Value::as_object).into_iter().flatten() {
        let found = sent.header(name);
        if found != wanted.as_str() {
            differ(format!("header {name} is {found:?}, not {wanted}"));
        }
    }
    match expected.get("idempotency_key") {
        None => {}
        Some(Value::Null) => {
            if let Some(found) = sent.header("Idempotency-Key") {
                differ(format!("an Idempotency-Key ({found}) where none belongs"));
            }
        }
        Some(label) => {
            let label = text(label, "idempotency_key");
            match sent.header("Idempotency-Key") {
                None | Some("") => differ(format!("no Idempotency-Key for the label `{label}`")),
                Some(found) => match keys.get(label) {
                    Some(known) if known != found => differ(format!("the label `{label}` has two keys")),
                    Some(_) => {}
                    None if keys.values().any(|other| other == found) => {
                        differ(format!("the label `{label}` shares its key with another label"))
                    }
                    None => {
                        keys.insert(label.to_owned(), found.to_owned());
                    }
                },
            }
        }
    }
    let body = sent.body.as_deref().unwrap_or_default();
    if let Some(wanted) = expected.get("json") {
        match serde_json::from_slice::<Value>(body) {
            Ok(found) if same_json(&found, wanted) => {}
            Ok(found) => differ(format!("json body is {found}, not {wanted}")),
            Err(_) => differ(format!("body is not JSON: {}", String::from_utf8_lossy(body))),
        }
    }
    if let Some(wanted) = expected.get("text") {
        if body != text(wanted, "text").as_bytes() {
            differ(format!("body is {:?}, not {wanted}", String::from_utf8_lossy(body)));
        }
    }
}

/// Compares everything the SDK sent and slept with the case's exchanges.
fn check_exchanges(events: &[Event], exchanges: &[Value], differences: &mut Vec<String>) {
    let mut keys = HashMap::new();
    let mut slept_ms: u128 = 0;
    let mut number = 0;
    for event in events {
        match event {
            Event::Sleep(time) => slept_ms += time.as_millis(),
            Event::Request(sent) => {
                number += 1;
                let Some(exchange) = exchanges.get(number - 1) else {
                    differences
                        .push(format!("request {number} ({} {}) comes after the last exchange", sent.method, sent.url));
                    continue;
                };
                let mut found = Vec::new();
                check_request(sent, &exchange["request"], &mut keys, &mut found);
                let wait = u128::from(exchange["wait_before_ms"].as_u64().expect("an exchange has wait_before_ms"));
                let fits = if wait == 0 { slept_ms == 0 } else { (wait..=wait + 1000).contains(&slept_ms) };
                if !fits {
                    found.push(format!("slept {slept_ms} ms before it, not {wait}"));
                }
                differences.extend(found.into_iter().map(|difference| format!("request {number}: {difference}")));
                slept_ms = 0;
            }
        }
    }
    if number < exchanges.len() {
        differences.push(format!("{} of {} exchanges were never asked for", exchanges.len() - number, exchanges.len()));
    }
    if slept_ms != 0 {
        differences.push(format!("slept {slept_ms} ms after the last request"));
    }
}

fn ids<T>(items: &[T], id: impl Fn(&T) -> &str) -> Value {
    json!({ "ids": items.iter().map(id).collect::<Vec<_>>() })
}

/// Makes the one SDK call a case names, and gives its result as the Calls table says.
async fn make_call(
    client: &Client,
    call: &Value,
    folder: &Path,
    progress: Option<&mut Vec<Value>>,
) -> Result<Value, Error> {
    let args = &call["args"];
    let arg = |name: &str| text(&args[name], name);
    let pause_after = args.get("pause_after").and_then(Value::as_u64);
    let max_polls = args.get("max_polls").and_then(Value::as_u64).map(|polls| polls as u32);
    let tiers: Vec<&str> =
        args.get("tiers").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    // One callback for uploads and exports: it writes the event down and asks to pause at event `pause_after`.
    let mut seen = progress.map(|events| {
        move |event: Value| {
            events.push(event);
            if Some(events.len() as u64) == pause_after {
                Flow::Pause
            } else {
                Flow::Continue
            }
        }
    });
    let name = format!("{}.{}", text(&call["resource"], "resource"), text(&call["method"], "method"));
    match name.as_str() {
        "videos.get" => Ok(json!({ "id": client.videos().get(arg("video_id")).await?.id })),
        "videos.delete" => client.videos().delete(arg("video_id")).await.map(|()| Value::Null),
        "videos.renditions" => Ok(ids(&client.videos().renditions(arg("video_id")).await?, |rendition| &rendition.id)),
        "videos.list" => Ok(ids(&client.videos().list().all().await?, |video| &video.id)),
        "liveEvents.list" => Ok(ids(&client.live_events().list().all().await?, |event| &event.id)),
        "liveEvents.createRegistration" => {
            let mut person = AddLiveEventRegistration::new(arg("first_name"), arg("last_name"), arg("email"));
            if let Some(notify) = args.get("notify") {
                person = person.notify(notify.as_bool().expect("notify is a boolean"));
            }
            let registration = client.live_events().create_registration(arg("live_event_id"), &person).await?;
            Ok(json!({ "id": registration.id, "join_url": registration.join_url.expose() }))
        }
        "stats.dailyRows" => Ok(ids(&client.stats().daily_rows().all().await?, |row| &row.id)),
        "operations.wait" => {
            let operations = client.operations();
            let operation = match max_polls {
                Some(max_polls) => operations.track(arg("operation_id")).max_polls(max_polls).wait().await?,
                None => operations.wait(arg("operation_id")).await?,
            };
            Ok(json!({ "id": operation.id, "status": operation.status.as_str() }))
        }
        "uploads.start" | "uploads.resume" => {
            let file = folder.join("in").join(arg("file"));
            let mut upload = match args.get("upload_session_id") {
                Some(session_id) => client.uploads().resume(text(session_id, "upload_session_id"), file),
                None => client.uploads().start(file),
            };
            if let Some(content_type) = args.get("content_type") {
                upload = upload.content_type(text(content_type, "content_type"));
            }
            if let Some(source_metadata) = args.get("source_metadata") {
                upload =
                    upload.source_metadata(source_metadata.as_object().expect("source_metadata is an object").clone());
            }
            if let Some(folder_id) = args.get("folder_id") {
                upload = upload.folder_id(folder_id.as_i64().expect("folder_id is a whole number").to_string());
            }
            if let Some(seen) = seen.as_mut() {
                upload = upload.on_progress(|progress| {
                    seen(json!({
                        "bytes_uploaded": progress.bytes_uploaded,
                        "total_bytes": progress.total_bytes,
                        "parts_completed": progress.parts_completed,
                        "total_parts": progress.total_parts,
                    }))
                });
            }
            let result = upload.await?;
            Ok(json!({ "complete": result.complete, "session_id": result.session_id, "video_id": result.video_id() }))
        }
        "exports.video" | "exports.library" => {
            let out = folder.join("out");
            let mut export = match args.get("video_id") {
                Some(video_id) => client.exports().video(text(video_id, "video_id"), out),
                None => client.exports().library(out),
            };
            if args.get("tiers").is_some() {
                export = export.tiers(tiers);
            }
            if let Some(max_polls) = max_polls {
                export = export.max_polls(max_polls);
            }
            if let Some(seen) = seen.as_mut() {
                export = export.on_progress(|progress| {
                    seen(json!({
                        "objects_completed": progress.objects_completed,
                        "total_objects": progress.total_objects,
                        "bytes_downloaded": progress.bytes_downloaded,
                    }))
                });
            }
            let outcome = export.await?;
            Ok(json!({ "downloaded_keys": outcome.downloaded_keys, "paused": outcome.paused }))
        }
        other => panic!("the Calls table has no `{other}`"),
    }
}

/// Every file under a folder, path (with `/`) to content.
fn files_under(folder: &Path, prefix: &str, found: &mut BTreeMap<String, String>) {
    for entry in std::fs::read_dir(folder).expect("the folder can be read") {
        let entry = entry.expect("the folder can be read");
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type().expect("the entry has a type").is_dir() {
            files_under(&entry.path(), &format!("{name}/"), found);
        } else {
            let content = std::fs::read(entry.path()).expect("the file can be read");
            found.insert(name, String::from_utf8_lossy(&content).into_owned());
        }
    }
}

fn files_of(case_files: Option<&Value>) -> BTreeMap<String, String> {
    let files = case_files.and_then(Value::as_object).into_iter().flatten();
    files.map(|(name, content)| (name.clone(), text(content, "file content").to_owned())).collect()
}

/// What playing a case's call left behind.
pub(super) struct Played {
    pub fake: Fake,
    pub folder: tempfile::TempDir,
    pub outcome: Result<Value, Error>,
    pub progress: Vec<Value>,
}

/// Makes the folder of a case and its call, over a fake that plays its exchanges.
/// `client` makes the client from the fake, so a test can set more on it.
pub(super) async fn play(case: &Value, client: impl FnOnce(&Fake) -> Client) -> Played {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let (inbox, out) = (folder.path().join("in"), folder.path().join("out"));
    std::fs::create_dir(&inbox).expect("in/ can be made");
    std::fs::create_dir(&out).expect("out/ can be made");
    for (name, content) in files_of(case.get("files")) {
        std::fs::write(inbox.join(name), content).expect("a file of the case can be written");
    }

    let exchanges = case["exchanges"].as_array().expect("a call case has exchanges");
    let fake = Fake::new(exchanges.iter().map(|exchange| answer(&exchange["response"])).collect());
    let client = client(&fake);
    let with_progress = case["expect"].get("progress").is_some() || case["call"]["args"].get("pause_after").is_some();
    let mut progress = Vec::new();
    let outcome = make_call(&client, &case["call"], folder.path(), with_progress.then_some(&mut progress)).await;
    Played { fake, folder, outcome, progress }
}

async fn play_call(case: &Value) -> Vec<String> {
    let mut differences = Vec::new();
    let Played { fake, folder, outcome, progress } = play(case, Fake::client).await;
    let (inbox, out) = (folder.path().join("in"), folder.path().join("out"));
    let given = files_of(case.get("files"));
    let exchanges = case["exchanges"].as_array().expect("a call case has exchanges");
    let expect = &case["expect"];

    check_exchanges(&fake.events(), exchanges, &mut differences);
    match (&outcome, expect.get("result"), expect.get("error")) {
        (Ok(found), Some(wanted), None) => {
            if !same_json(found, wanted) {
                differences.push(format!("result is {found}, not {wanted}"));
            }
        }
        (Err(error), None, Some(wanted)) => {
            let found = error_values(error);
            for (key, wanted) in wanted.as_object().expect("`error` is an object") {
                let found = found.get(key).unwrap_or(&Value::Null);
                if !same_json(found, wanted) {
                    differences.push(format!("error `{key}` is {found}, not {wanted} ({error})"));
                }
            }
        }
        (Ok(found), None, Some(wanted)) => differences.push(format!("returned {found}, not the error {wanted}")),
        (Err(error), Some(wanted), None) => differences.push(format!("failed with {error:?}, not the result {wanted}")),
        _ => panic!("a case has exactly one of `result` and `error`"),
    }
    if let Some(wanted) = expect.get("progress") {
        let found = Value::Array(progress);
        if !same_json(&found, wanted) {
            differences.push(format!("progress is {found}, not {wanted}"));
        }
    }
    if let Some(wanted) = expect.get("files") {
        let mut found = BTreeMap::new();
        files_under(&out, "", &mut found);
        if found != files_of(Some(wanted)) {
            differences.push(format!("out/ holds {found:?}, not {wanted}"));
        }
    }
    let mut left = BTreeMap::new();
    files_under(&inbox, "", &mut left);
    if left != given {
        differences.push(format!("in/ now holds {left:?}"));
    }
    let mut names: Vec<String> = std::fs::read_dir(folder.path())
        .expect("the folder can be read")
        .map(|entry| entry.expect("the folder can be read").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    if names != ["in", "out"] {
        differences.push(format!("the folder holds {names:?}, not only in/ and out/"));
    }
    differences
}

fn play_webhook(case: &Value) -> Vec<String> {
    let secrets: Vec<&str> =
        case["secrets"].as_array().expect("`secrets` is a list").iter().filter_map(Value::as_str).collect();
    let valid =
        crate::webhooks::verify_signature(&secrets, text(&case["body"], "body").as_bytes(), case["signature"].as_str());
    if Value::Bool(valid) == case["expect"]["valid"] {
        Vec::new()
    } else {
        vec![format!("the check answered {valid}, not {}", case["expect"]["valid"])]
    }
}

#[tokio::test]
async fn the_sdk_passes_every_conformance_case() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance/cases");
    let mut files: Vec<String> = std::fs::read_dir(&folder)
        .expect("conformance/cases can be read")
        .map(|entry| entry.expect("conformance/cases can be read").file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".json"))
        .collect();
    files.sort();

    let (mut played, mut passed) = (Vec::new(), 0);
    let mut failures = Vec::new();
    for file in &files {
        for case in load_cases(file) {
            let id = text(&case["id"], "id").to_owned();
            let differences = match text(&case["kind"], "kind") {
                "call" => play_call(&case).await,
                "webhook" => play_webhook(&case),
                other => vec![format!("a kind of case this runner does not know: {other}")],
            };
            if differences.is_empty() {
                passed += 1;
            } else {
                let disputed = DISPUTED.iter().find(|(disputed, _)| *disputed == id);
                let note = disputed.map(|(_, reason)| format!("\n    disputed: {reason}")).unwrap_or_default();
                failures.push(format!("{id}{note}\n    {}", differences.join("\n    ")));
            }
            played.push(id);
        }
    }

    let unique: std::collections::HashSet<&String> = played.iter().collect();
    assert_eq!(unique.len(), played.len(), "two cases share an id");
    for (id, _) in DISPUTED {
        assert!(played.iter().any(|played| played == id), "DISPUTED names {id}, which is not a case");
    }
    println!("conformance: {passed} of {} cases passed", played.len());
    assert!(failures.is_empty(), "{} of {} cases failed:\n\n{}\n", failures.len(), played.len(), failures.join("\n\n"));
    assert_eq!(played.len(), TOTAL, "the hub has {TOTAL} cases");
}

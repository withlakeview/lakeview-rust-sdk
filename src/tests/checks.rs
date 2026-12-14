//! What the client checks before it sends, and what it keeps out of sight.

use super::{case_response, video_json, Answer, Fake};
use crate::generated::models::TestAccount;
use crate::params::{LiveStreamsPlaybackQuery, SearchQuery};
use crate::{Client, Error};
use serde_json::json;
use std::sync::Mutex;

#[test]
fn a_boolean_filter_is_sent_as_1_or_0() {
    let query = SearchQuery::new("cats").relax_dedup(true).relax_cap(false).to_query();
    assert!(query.contains(&("relax_dedup".to_owned(), "1".to_owned())), "{query:?}");
    assert!(query.contains(&("relax_cap".to_owned(), "0".to_owned())), "{query:?}");
    let query = LiveStreamsPlaybackQuery::new().hls_copy(true).to_query();
    assert_eq!(query, [("hls_copy".to_owned(), "1".to_owned())]);
}

#[test]
fn a_token_that_cannot_be_a_header_is_refused_when_the_client_is_built() {
    let error = Client::new("lv_secret-token\n").expect_err("a token with a line break cannot be sent");
    assert!(matches!(error, Error::InvalidArgument(_)), "{error:?}");
    assert!(!error.is_retryable());
    assert!(!format!("{error} {error:?}").contains("lv_secret-token"));
}

#[test]
fn an_address_that_is_not_a_url_is_refused_when_the_client_is_built() {
    let error = Client::builder("token").base_url("https://").build().expect_err("there is no host");
    assert!(matches!(error, Error::InvalidArgument(_)), "{error:?}");
}

#[test]
fn a_trace_id_that_is_not_a_ulid_is_refused_before_anything_is_sent() {
    let client = Fake::new(Vec::new()).client();
    let not_ulids = [
        "checkout-42",
        "checkout\n42",
        // One character short, a letter Crockford base 32 leaves out, and more than 128 bits.
        "01JQ8Z5K3V9X2M4N6P8R0T1W3",
        "01JQ8Z5K3V9X2M4N6P8R0T1W3U",
        "81JQ8Z5K3V9X2M4N6P8R0T1W3Y",
    ];
    for id in not_ulids {
        let error = client.with_trace_id(id).expect_err("the id is no ULID");
        assert!(matches!(error, Error::InvalidArgument(_)), "{id:?}: {error:?}");
    }
    client.with_trace_id("01jq8z5k3v9x2m4n6p8r0t1w3y").expect("a ULID in lower case is one too");
}

#[tokio::test]
async fn an_id_that_is_empty_or_a_dot_segment_is_refused_before_anything_is_sent() {
    let fake = Fake::new(Vec::new());
    let client = fake.client();
    for id in ["", ".", ".."] {
        let errors = [
            client.videos().get(id).await.expect_err("no Video has this id"),
            client.videos().delete(id).await.expect_err("no Video has this id"),
            client.operations().get(id).await.expect_err("no Operation has this id"),
            client.folders().share_links(id).await.expect_err("no Folder has this id"),
            client.exports().video(id, "unused").await.expect_err("no Video has this id"),
        ];
        for error in errors {
            assert!(matches!(error, Error::InvalidArgument(_)), "{id:?}: {error:?}");
        }
    }
    assert!(fake.requests().is_empty(), "{:?}", fake.requests());
}

#[tokio::test]
async fn a_limit_of_no_polls_is_refused_before_anything_is_sent() {
    let fake = Fake::new(Vec::new());
    let client = fake.client();
    let waited = client.operations().track("op-1").max_polls(0).wait().await.expect_err("no poll is allowed");
    assert!(matches!(waited, Error::InvalidArgument(_)), "{waited:?}");
    let exported = client.exports().library("unused").max_polls(0).await.expect_err("no poll is allowed");
    assert!(matches!(exported, Error::InvalidArgument(_)), "{exported:?}");
    assert!(fake.requests().is_empty(), "{:?}", fake.requests());
}

#[tokio::test]
async fn the_callers_own_idempotency_key_is_sent_on_every_try() {
    use crate::params::{CreateScreening, ReserveLiveStream};
    let fake = Fake::new(Vec::new());
    let client = fake.client();
    let reserve = ReserveLiveStream::new("Launch");
    client.live_streams().reserve_with_idempotency_key(&reserve, "order-7").await.expect_err("nothing answers");
    let create = CreateScreening::new("Premiere");
    client.screenings().create_with_idempotency_key(&create, "order-8").await.expect_err("nothing answers");
    let keys: Vec<_> = fake.requests().iter().map(|sent| sent.header("Idempotency-Key").map(str::to_owned)).collect();
    let (seven, eight) = (Some("order-7".to_owned()), Some("order-8".to_owned()));
    assert_eq!(keys, [seven.clone(), seven.clone(), seven, eight.clone(), eight.clone(), eight]);

    // A key that cannot be a header is refused once, not sent three times as a network failure.
    for key in ["", "order 7", "order\n7"] {
        let error = client.live_streams().reserve_with_idempotency_key(&reserve, key).await.expect_err("no header");
        assert!(matches!(error, Error::InvalidArgument(_)), "{key:?}: {error:?}");
    }
    assert_eq!(fake.requests().len(), 6);
}

#[tokio::test]
async fn a_client_without_a_token_sends_no_authorization_header() {
    let fake = Fake::new(vec![Answer::json(200, json!({ "data": video_json("vid-1") }))]);
    let client = Client::over(super::BASE_URL, "", Box::new(fake.clone()), Box::new(fake.clone()));
    client.videos().get("vid-1").await.expect("the Video is read");
    let sent = fake.requests();
    assert_eq!(sent[0].url, format!("{}/videos/vid-1", super::BASE_URL));
    assert_eq!(sent[0].header("Authorization"), None);
    // With a token the header is there, so its absence above is the empty token's doing.
    let fake = Fake::new(vec![Answer::json(200, json!({ "data": video_json("vid-1") }))]);
    fake.client().videos().get("vid-1").await.expect("the Video is read");
    assert_eq!(fake.requests()[0].header("Authorization"), Some("Bearer test-token"));
}

#[tokio::test]
async fn a_list_answer_whose_data_is_no_list_is_a_missing_field() {
    let fake = Fake::new(vec![Answer::json(200, json!({ "data": { "id": "vid-1" } }))]);
    let error = fake.client().folders().share_links("12").await.expect_err("`data` is no list");
    assert!(matches!(&error, Error::MissingField { field, status: 200, .. } if field == "data"), "{error:?}");
}

#[tokio::test]
async fn the_capabilities_list_carries_its_meta() {
    let capability = super::spec::sample_of("CapabilityResource", "uploads");
    let plan = json!({ "webinars": true, "studio": false });
    let test_account = json!({ "expires_at": "2026-01-01T12:00:00Z", "claim_url": null });
    let answers = vec![
        Answer::json(200, json!({ "data": [capability], "meta": { "plan": plan, "test_account": test_account } })),
        Answer::json(200, json!({ "data": [], "meta": { "plan": plan } })),
        Answer::json(200, json!({ "data": [] })),
    ];
    let fake = Fake::new(answers);
    let client = fake.client();

    let list = client.capabilities().list().await.expect("the list is read");
    assert_eq!(list.data.len(), 1);
    assert_eq!((list.meta.plan.webinars, list.meta.plan.studio), (true, false));
    let test_account = list.meta.test_account.expect("a test account's key");
    assert_eq!((test_account.expires_at.as_str(), test_account.claim_url), ("2026-01-01T12:00:00Z", None));

    let list = client.capabilities().list().await.expect("the list is read");
    assert!(list.data.is_empty() && list.meta.test_account.is_none());

    let error = client.capabilities().list().await.expect_err("`meta` is always sent");
    assert!(matches!(&error, Error::MissingField { field, status: 200, .. } if field == "meta"), "{error:?}");
}

#[tokio::test]
async fn an_upload_names_its_session_before_the_first_part_so_a_failed_one_can_be_resumed() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join("clip.mp4");
    std::fs::write(&file, "0123456789").expect("the file can be written");
    // The session is created, then storage refuses the first part for good.
    let created = case_response("uploads/part-403-is-not-retried", 0);
    let fake = Fake::new(vec![Answer::json(201, created), Answer::empty(403)]);
    let seen = Mutex::new(None);

    let client = fake.client();
    let result =
        client.uploads().start(&file).on_session(|id| *seen.lock().expect("the lock") = Some(id.to_owned())).await;

    assert!(matches!(result, Err(Error::Storage { status: Some(403), .. })), "{result:?}");
    assert_eq!(seen.lock().expect("the lock").as_deref(), Some("u-1"));
}

#[test]
fn a_test_account_prints_neither_its_token_nor_the_command_that_holds_it() {
    use crate::wire::{Doc, FromWire};
    let account = TestAccount::from_wire(
        &json!({ "id": "15", "type": "test-accounts", "attributes": {
            "token": "15|lv_secret", "expires_at": "2026-12-12T12:00:00Z",
            "claim_url": "https://withlakeview.com/claim/claim-secret",
            "mcp_url": "https://withlakeview.com/mcp",
            "claude_mcp_add": "claude mcp add lakeview --header \"Authorization: Bearer 15|lv_secret\"",
        }}),
        &Doc::none(),
    )
    .expect("the account is read");
    let shown = format!("{account:?}");
    assert!(!shown.contains("lv_secret") && !shown.contains("claim-secret"), "{shown}");
    assert!(account.claude_mcp_add.expose().contains("15|lv_secret"));
}

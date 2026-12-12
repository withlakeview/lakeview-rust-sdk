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

#[tokio::test]
async fn a_trace_id_that_cannot_be_a_header_is_the_same_as_none() {
    let fake = Fake::new(vec![Answer::json(200, json!({ "data": video_json("vid-1") }))]);
    fake.client().with_trace_id("checkout\n42").videos().get("vid-1").await.expect("the Video is read");
    let sent = fake.requests();
    assert_eq!(sent[0].trace_id().len(), 26, "a fresh ULID was sent in its place");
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

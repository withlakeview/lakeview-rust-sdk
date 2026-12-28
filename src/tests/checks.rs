//! What the client checks before it sends, and what it keeps out of sight.

use super::spec::sample_of;
use super::{case_response, video_json, Answer, Fake};
use crate::params::{AllowsDownload, LiveStreamsPlaybackQuery, SearchQuery};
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
async fn an_id_that_is_empty_or_a_dot_segment_is_refused_before_anything_is_sent() {
    let fake = Fake::new(Vec::new());
    let client = fake.client();
    for id in ["", ".", ".."] {
        let errors = [
            client.videos().get(id).await.expect_err("no Video has this id"),
            client.videos().delete(id).await.expect_err("no Video has this id"),
            client.operations().get(id).await.expect_err("no Operation has this id"),
            client.folders().share_links(id).await.expect_err("no Folder has this id"),
            client.exports().manifest_for_video(id).await.expect_err("no Video has this id"),
        ];
        for error in errors {
            assert!(matches!(error, Error::InvalidArgument(_)), "{id:?}: {error:?}");
        }
    }
    assert!(fake.requests().is_empty(), "{:?}", fake.requests());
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
async fn turning_downloads_off_on_a_link_sends_false_and_reads_the_changed_link() {
    let answer = |schema, id| {
        let mut link = sample_of(schema, id);
        link["attributes"]["allows_download"] = json!(false);
        Answer::json(200, json!({ "data": link }))
    };
    let fake = Fake::new(vec![answer("WatchLinkResource", "wl-1"), answer("FolderShareLinkResource", "sl-1")]);
    let client = fake.client();
    let off = AllowsDownload::new(false);

    let watch_link = client.videos().update_watch_link("wl-1", &off).await.expect("the watch link is changed");
    let share_link = client.folders().update_share_link("sl-1", &off).await.expect("the share link is changed");

    assert_eq!((watch_link.id.as_str(), watch_link.allows_download), ("wl-1", false));
    assert_eq!((share_link.id.as_str(), share_link.allows_download), ("sl-1", false));
    let sent = fake.requests();
    for (request, path) in sent.iter().zip(["/watch-links/wl-1", "/folder-share-links/sl-1"]) {
        assert_eq!((request.method.as_str(), request.url.clone()), ("PATCH", format!("{}{path}", super::BASE_URL)));
        assert_eq!(request.body.as_deref(), Some(br#"{"allows_download":false}"#.as_slice()));
    }
}

#[tokio::test]
async fn a_list_answer_whose_data_is_no_list_is_a_missing_field() {
    let fake = Fake::new(vec![Answer::json(200, json!({ "data": { "id": "vid-1" } }))]);
    let error = fake.client().folders().share_links("12").await.expect_err("`data` is no list");
    assert!(matches!(&error, Error::MissingField { field, status: 200, .. } if field == "data"), "{error:?}");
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

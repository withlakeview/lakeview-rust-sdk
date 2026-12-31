# Changelog

All notable changes to this crate are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow [Semantic Versioning](https://semver.org). While the version is 0.x, a breaking change raises the minor version.

## [0.8.2] - 2026-12-31

### Added

- Set `replace_video_id` on `CreateUploadSession` to replace a Video's Source. The session's purpose is `replace_source`. Only the change in size counts against your storage Quota.
- Export manifests and operations can report `trim_pending` as the reason for skipping a Video. Read the export again once the cut plays.

## [0.8.1] - 2026-12-31

This release reads answers from older Lakeview servers. A field an older Lakeview does not send yet reads as empty instead of failing the call with `Error::MissingField`. A Video's `search_listing` reads as `false`, an Export Manifest's `skipped` as an empty list and a field with a closed set of words as `Unknown("")`. Only an answer without required `data`, a resource without `id` or a list page without its paging fields still gives `Error::MissingField`.

### Added

- `uploads().start(file, content_type).send_with_session_id().await` returns the session id with every error after the SDK reads the session. Lakeview may already have finalized the upload. Check `uploads().get(&id)` before resuming.

### Changed

- Writes and both export reads have 30 seconds per try. Other GET requests still have 8 seconds and file transfers have 300 seconds.

### Fixed

- A successful write returns the resource even when Lakeview leaves out an attribute or sends it as null.

## [0.8.0] - 2026-12-30

The four Lakeview SDKs now follow one set of rules, and what they did beyond the API is gone. Every change marked Breaking needs a change in code that used the old form.

The deployed Lakeview omits `search_listing` and `search_markup` from Videos. Every read or write that returns a Video, including `videos().get()` and `videos().update()`, fails with `Error::MissingField` for `search_listing`. A write may still have taken effect.

Every nonempty Video list fails. One Video with the missing field fails the whole page. When Lakeview creates a Video at finalization, `uploads().start()` and `uploads().resume()` fail while reading that Video. Use the release after 0.8.0, which reads these fields as empty and works with any Lakeview, or stay on 0.6.0 until Lakeview sends them.

### Added

- A Video has `search_listing`, the switch that lets search engines list it, and `search_markup`, the schema.org `VideoObject` and the key moments a page that embeds the Video prints, or `None` while the Video is not listed. `VideoMetadata`, the body of `videos().update()`, takes `search_listing`; only the owner or an admin may send it.

### Changed

- Breaking: a dry run is the call's name and `_dry_run`, as in every Lakeview SDK. `preview_create_session` is `create_session_dry_run`, `preview_reprocess` is `reprocess_dry_run`, `preview_retry_failed` is `retry_failed_dry_run`, `preview_retranscribe` is `retranscribe_dry_run`, `preview_transcribe_anyway` is `transcribe_anyway_dry_run`, and `preview_request_caption_translations` is `request_caption_translations_dry_run`.
- Breaking: `uploads().start(file, content_type)` and `audio_tracks().upload(video_id, file, content_type, duration_seconds)` take the file's content type, such as `"video/mp4"` or `"audio/mpeg"`, and send it as it is. The SDK no longer reads a type from the file's ending, and `Upload::content_type` is gone. A type Lakeview does not take is now refused by Lakeview, as an `Error::Api`, not by the SDK as `Error::InvalidArgument`.
- Breaking: an upload runs to its end or fails. The closure given to `on_progress` returns nothing, so it can no longer pause the upload.
- Breaking: `UploadResult::video` is the `Video`, not an `Option`. Read the id as `upload.video.id`.
- Breaking: `ApiError::category` is the `meta.category` of the error answer and nothing else. It is `None` when the answer names no category; the SDK no longer fills in a category of its own for the code. Lakeview sends the category with every error.
- `ApiErrorKind` is written from the error codes of the API spec. Its variants and `as_str()` are unchanged.

### Removed

- Breaking: `Flow`, which only paused an upload, and `UploadResult::complete` and `UploadResult::video_id()`, which only told a paused upload from a finished one.
- Breaking: `Upload::on_session`. To be able to continue an upload after a failure, make the Upload Session with `uploads().create_session()`, keep its id, and send the file with `uploads().resume(session_id, file)`. `resume` sends only the parts Lakeview does not have yet and can be called again.
- Breaking: `ApiErrorKind::category()`. Read `ApiError::category`.
- Breaking: `DEFAULT_BASE_URL`. A client made without `ClientBuilder::base_url` still talks to `https://withlakeview.com/api/v1`.

## [0.7.0] - 2026-12-30

The videos an Export skipped, and the error kind for the Overage limit.

The deployed Lakeview omits `skipped` from Export Manifests. `exports().manifest_for_video()` always fails with `Error::MissingField` for `skipped`. `exports().get()` fails with the same error once the Export finishes and returns its manifest. Use the release after 0.8.0, which reads a missing `skipped` as empty, or stay on 0.6.0 for exports until Lakeview sends `skipped`.

### Added

- `skipped` on an Export Manifest: each video whose requested files were refused on this read, with its `video_id`, `title` and `reason` (`video_archived`, `no_edition` or `video_deleted`), each with a doc comment.
- `ApiErrorKind::OverageLimitReached`, the kind of a 402 error answer (category `Quota`): the action would pass the most Overage the plan allows in a billing period. Lakeview support can raise that limit, or it resets with the next period.

## [0.6.0] - 2026-12-29

A webhook delivery without `Lakeview-Signature` is now refused by default. See "Changed".

### Changed

- Breaking: `webhooks::verify` refuses deliveries without `Lakeview-Signature` by default. If a proxy drops `Lakeview-Signature` or test fixtures use `Signature` alone, pass `&Check::default().allow_missing_timestamp()` to `verify` until you fix the proxy or fixtures. This option will be removed in a later release.

## [0.5.0] - 2026-12-28

Your own idempotency key, audio track uploads, a registrant's link again, deleting a viewer, and more time for a call that finishes an upload. A meeting or import address is now a `Secret`; see "Changed".

### Added

- `Client::with_idempotency_key` gives a write your own idempotency key, so the same call made again, from another process too, is not applied twice.
- `audio_tracks().upload()` uploads an aac, mp3 or wav file in parts as another audio track of a Video.
- `live_events().send_registration_link()` emails a registrant their join link again. `viewers().delete()` removes one person from the record of who watched.
- `Operation::subject`: the Video the work is for, when the call asks for it with `include`.
- `registration_limit` on a Live Event, and `participants_told` when a meeting is booked: you confirm that the people in the call know that it is recorded and shown live.
- `allows_download` on watch links and Folder share links: set it when you make a link to let anyone who has it save the source file, and read it on created and listed links. `videos().update_watch_link()` and `folders().update_share_link()` change it on a link that was already sent.

### Fixed

- A call that finalizes an upload or replaces a Video's Source now has 30 seconds for its answer instead of 8. Lakeview can take 25 seconds to finalize a large file, and the SDK could report a failure although the Video was made.

### Changed

- Breaking: `meeting_url` on `CreateMeetingBridge` and `StoreLiveEvent`, and `url` on `CreateImport`, are a `Secret`, so they stay out of debug output: a meeting link can hold the passcode, and an import address its signature. Pass `Secret::new(url)`.

## [0.4.0] - 2026-12-26

Event Files, a planned length for events, preparing a live stream early, and a webhook check that refuses an old delivery. One error kind is gone; see "Removed".

### Added

- `webhooks::verify` checks a delivery by its `Lakeview-Signature` header, which carries the time of sending and a signature over that time and the body. A delivery that has it passes only on that signature, and only while its time is within 5 minutes of the clock (`Check::tolerance`), so a captured delivery cannot be sent again later. A delivery without it passes on `Signature` alone unless `Check::require_timestamp` is set. `webhooks::verify_signature` is unchanged: it checks `Signature` alone and gives no protection against a replay.
- `live_streams().prepare()` asks Lakeview to prepare a scheduled stream for its encoder now instead of 30 minutes before its start, so the encoder can connect early. It returns the Live Stream.
- `LiveStream::preparation` and `LiveStreamCredential::preparation`: `state` (`not_prepared`, `preparing`, `ready` or `unable`), `reason` and `prepares_at`, as the API sends them, or `None` once the stream has a feed or ended, and for a stream on a server that needs no preparing.
- `ApiErrorKind::UploadSizeUnverified`, in the `server` category: storage could not report the size of an uploaded file, so the Upload Session failed; start a new upload.
- `expected_viewers` on `StoreLiveEvent`, `RescheduleLiveEvent` and `CreateMeetingBridge`: the expected number of concurrent viewers, up to your Team's realtime limit.
- `LiveStream::ingest_server_url` and `LiveStreamCredential::ingest_server_url`: the RTMP server address to enter in your encoder. Read it again after moving the scheduled start.
- `recording_source` on `LiveStreamBridge` and `LiveStreamCredentialBridge`: which recording the replay came from. `OperationError::message`: a short explanation for the customer.
- `RestreamDestination::delivery` (`applied`, `pending` or `refused`): whether Lakeview's current settings for the destination reached the live server, and `RestreamDestination::delivery_refusal` (`stale`, `too_many_destinations` or `None`), the reason for a refusal.
- Event Files, the PDFs an event shares with its viewers: `live_events().files()`, `add_file()`, `share_file()`, `replace_file()` and `delete_file()`. Their error kinds are `LiveEventNotLive`, `EventFileWrongType`, `EventFileTooLarge`, `EventFileLimitReached`, `EventFileInfected` and `EventFileCheckUnavailable`.
- `embed_only` on a Live Event, and `external_id` on a registration.
- `planned_minutes` on `StoreLiveEvent`, `RescheduleLiveEvent` and a Live Event: how long you plan the event to last. It sets the end of the entry in registrants' calendars.
- The `registration.cancelled` webhook event.

### Changed

- A request that carries a file, such as captions, now has 300 seconds for its answer instead of 8.
- `live_events().delete_registration()`: removing a registration works however the person registered. Before the event starts, Lakeview now emails them that it is cancelled, unless they were added with `notify` false.

### Removed

- `ApiErrorKind::LiveDisabled`. The API no longer returns the code `live_disabled`; an error that still carried it would be `ApiErrorKind::Unknown`. This is a breaking change.

## [0.3.0] - 2026-12-16

The SDK is plain: every call, model and parameter type is generated from the API's description, and it sends one request per call. It does not poll, wait or download. You read a status and loop yourself.

### Added

- `operations().get()`, `exports().create()` and `exports().get()`, to read an Operation or an export until it has ended. `poll_after_seconds` on each says how long the API asks you to wait.
- `exports().manifest_for_video_with()`, which takes the `tiers` to add.
- The single steps of an upload: `uploads().create_session()`, `uploads().resume_session()` and `uploads().finalize()`, and for an audio track `audio_tracks().create_upload()` and `audio_tracks().finalize_upload()`. `uploads().start()` and `uploads().resume()` still send a Video file whole, with progress and pause.
- `FilePart`, a file's name and bytes, for a call that sends a file in a form.
- `Video::available_actions`: the actions the Video can take now, each named by the `id` of a capability. It is read from the Video's own `meta`, which the API always sends; an answer without it is a decode error.
- A Folder has its `videos_count` and `subfolders_count`, read from the Folder's own `meta`. Each is `None` where the API leaves it out.
- `include` on every call that can return related records. Such a call has a second form ending in `_with` that takes the list: `videos().get_with(id, &VideosGetQuery::new().include(vec![VideosGetQueryInclude::Renditions]))`, and the same for `create_with`, `update_with`, `archive_with` and the others on Videos and Folders, and `uploads().finalize_with()`. `VideosListQuery` and `FoldersListQuery` have `include` too. A call that answers with an Operation takes `include` as well (`operations().get_with()`, `videos().reprocess_with()`), but an `Operation` has no field for its subject yet, so it adds nothing there.

### Changed

- Breaking: `capabilities().list()` returns one `Capability` in place of a `Vec<Capability>`. What the Team can do is in `actions`, each a `CapabilityAction`; `plan` says whether the Plan has webinars and the Studio, and `test_account` is there for a test account's key.
- Breaking: every id is a `String`, as the API writes it: `team_id`, the `id` of `created_by`, `field_schema_id` (also where it is sent) and a transcript segment's `id` were `i64`.
- Breaking: an Operation's `progress.stages` is a map of stage name to its `status` and `percentage`, and a processing job's `stages` and a Video's `processing_stages` are maps of stage name to status, each in place of a `serde_json::Value`.
- Breaking: a cost preview (`videos().preview_reprocess()` and the other `preview_` calls) returns a `CostEstimate` in place of an `OperationCost`, with the same fields and an `id`. Its verdict is a `CostEstimateVerdict`.
- Breaking: `folders().move_to()` is `folders().r#move()`.
- Breaking: an Operation's `result` is an `OperationResult` in place of a `serde_json::Map`, an export manifest's `tiers` are `ExportManifestExportTier` in place of `serde_json::Value`, its `objects` are `ExportManifestObject`, and an export Operation's `manifest` is an `ExportOperationManifest` with its own types.
- Breaking: the types `CapabilityAbility`, `CapabilityCostModel`, `CapabilityCostModelMeter`, `CapabilityFeature`, `CapabilityOperation` and `SearchResultsData` are gone; the API's description no longer has them.
- Breaking: `assets().attach()` takes a `CreateCaption` and `assets().update()` an `EditCaption`, each built from a `FilePart`, in place of the bytes and the file name as arguments.
- Breaking: `search().query()` returns a `Search`; the type was named `SearchResults`.
- Breaking: an HLS link's `url` and a playback caption's `url` are a `Secret`; each was a `String`. Call `.expose()` to read one. `LivePlayback::whep_url` is a `Secret` in place of a `PresignedUrl`: it has `.expose()` and no `without_query()`. A field is a `Secret` when the API's description marks it as a credential, so a test account's `claim_url` and `claude_mcp_add`, a join link, a guest link, a watch link, a Folder share link and the playback addresses stay hidden in `Debug` output as before.
- Breaking: a filter that takes several words takes a `Vec`, and the SDK joins it with commas; each took one comma-separated `String`. `VideosListQuery::tags()` and `custom_fields_missing()` take a `Vec<String>`, `origin()` a `Vec<VideosListQueryOrigin>` and `ExportsManifestForVideoQuery::tiers()` a `Vec<ExportsManifestForVideoQueryTier>`. An empty `Vec` is not sent.
- Breaking: `created_by` is a `Maker`, with a `MakerType`, on every model. The types named after each model (`VideoCreatedBy`, `VideoCreatedByType`, `FolderCreatedBy` and so on) are gone; the fields are the same.
- Breaking: `WebhookEndpointInputSubscription` is named `WebhookSubscription`, with the same variants.
- Breaking: the SDK sends no `X-Trace-Id`. `Error::trace_id()` and `ApiError::trace_id` are the id Lakeview gave the request, on an API error only. `Error::Transport` has no `trace_id`.
- A Folder id is sent as the text it is. An id made of digits was sent as a number before.

### Removed

- Breaking: `operations().wait()`, `operations().track()`, `TrackedOperation` and `DEFAULT_MAX_POLLS`. Read the Operation with `operations().get()` until its `status` is no longer `queued` or `running`, and check the status yourself: `Error::OperationFailed`, `Error::OperationTimedOut` and `Error::UnexpectedOperationStatus` are gone with them.
- Breaking: the export downloader: `exports().video()`, `exports().library()`, `ExportDownload`, `ExportObject`, `ExportOutcome`, `ExportProgress`, and `Error::UnsafeExportKey`, `Error::ExportManifestMissing` and `Error::ExportKeyDropped`. Take the list from `exports().manifest_for_video()`, or from `exports().create()` and then `exports().get()`, and download each object's `url` with your own HTTP client. Check that an object's `key` stays inside your folder before you write to it.
- Breaking: `Client::with_trace_id()`.
- Breaking: `videos().page()` and `Page`. Read `videos().list()` or `list_with()`; a list has no totals.
- Breaking: `videos().get_with_include()` and `folders().get_with_include()`. Call `get_with()` with a query whose `include` names the related records, each a variant of the query's own enum in place of a `&str`.
- Breaking: `folders().top_level()` and `folders().inside()`. Call `folders().list_with(&FoldersListQuery::new().parent_id("null"))`, or `parent_id(id)` for the Folders inside one.
- Breaking: `screenings().revoke_hls_link()`. An HLS link is a watch link: call `videos().revoke_watch_link()` with its id.
- Breaking: `uploads().preview()`. Call `uploads().preview_create_session()` with the file's name, size and type.
- Breaking: `audio_tracks().upload()`. Call `audio_tracks().create_upload()`, PUT each part to its presigned URL, then `audio_tracks().finalize_upload()` with the ETags.
- Breaking: `live_streams().reserve_with_idempotency_key()` and `screenings().create_with_idempotency_key()`. Each call sends a key of its own across its tries; call `reserve()` or `create()`.
- Breaking: `ApiError::cost`. Ask for the cost with a `preview_` call before the real one.
- Reading a number where the API says text, and `[]` where it says a map. The API sends neither, so each is an `Error::InvalidField`.

## [0.2.0] - 2026-12-13

### Added

- `live_events()`: create, list, read, edit, reschedule and cancel Live Events; add, list, read and remove their registrations; make and revoke a Studio guest link. A new encoder event carries its `ingest` address and stream key.
- A registration's `join_url` and a Studio guest link's `url` are `Secret`s, since each lets its holder in.
- Webhook endpoints can subscribe to `live_event.scheduled`, `live_event.started`, `live_event.ended`, `live_event.cancelled`, `live_event.replay_ready` and `registration.created`.

## [0.1.0] - 2026-12-12

### Added

- A client for every operation of version 1 of the Lakeview API, with typed request bodies, filters and results. The API address can be set; the default is `https://withlakeview.com/api/v1`.
- Lists as streams (`ListStream`), with `next()` and `all()`. Cursor lists are read page by page, page-numbered lists whole before the first item.
- Uploads in parts with progress, pause and resume; an upload cost preview; audio track uploads.
- `operations().wait()` and `operations().track(id).max_polls(n)` to wait for an Operation. A limit of 0 polls is refused.
- Export downloads for one Video or the whole library, with progress. A download that fails or is dropped half way leaves no partial file.
- `webhooks::verify_signature` to check a webhook delivery without a web framework.
- One `Error` enum with `ApiErrorKind` for the API's error codes, and `is_retryable()`. The enum, its variants with fields and every struct you only read can gain members in a later version.
- An id that is empty, `.` or `..` is refused before a request is sent.
- A Folder's id is a `String` wherever it is read or sent, so one read from an answer goes into the next call as it is.
- Retries: up to 3 tries, 250 ms and 500 ms apart plus the wait the server asks for, with one idempotency key across the tries of a write. `live_streams().reserve_with_idempotency_key` and `screenings().create_with_idempotency_key` send your own key.
- An `X-Trace-Id` on every API request: your own through `Client::with_trace_id`, which must be a ULID, or a fresh ULID per call. A failed request's id is in `Error::trace_id()` and in the error's message.
- `videos().get_with_include` and `folders().get_with_include` to load related records, typed.
- Time limits: 3 s to connect and 8 s for an API answer; 300 s for a part upload; an export download fails after 60 s without a byte, with no limit on the whole transfer.
- `Secret` and `PresignedUrl`, which hide their values in `Debug` output. Credentials, presigned URLs and playback addresses that carry a viewer's token are read as one of the two.
- `test_accounts().create()` for a 12-hour test account.

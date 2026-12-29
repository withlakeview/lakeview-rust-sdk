// Written by scripts/generate.py from api.json. Do not edit.

#[allow(unused_imports)]
use super::models::{self, *};
#[allow(unused_imports)]
use super::params::*;
use crate::http::ApiRequest;
use crate::list::{self, ListStream};
use crate::wire::{enc, ToWire};
use crate::{Client, Error};

impl Client {
    /// The `apiTokens` calls.
    pub fn api_tokens(&self) -> ApiTokens<'_> {
        ApiTokens { client: self }
    }

    /// The `assets` calls.
    pub fn assets(&self) -> Assets<'_> {
        Assets { client: self }
    }

    /// The `audioTracks` calls.
    pub fn audio_tracks(&self) -> AudioTracks<'_> {
        AudioTracks { client: self }
    }

    /// The `capabilities` calls.
    pub fn capabilities(&self) -> Capabilities<'_> {
        Capabilities { client: self }
    }

    /// The `exports` calls.
    pub fn exports(&self) -> Exports<'_> {
        Exports { client: self }
    }

    /// The `fieldSchemas` calls.
    pub fn field_schemas(&self) -> FieldSchemas<'_> {
        FieldSchemas { client: self }
    }

    /// The `folders` calls.
    pub fn folders(&self) -> Folders<'_> {
        Folders { client: self }
    }

    /// The `imports` calls.
    pub fn imports(&self) -> Imports<'_> {
        Imports { client: self }
    }

    /// The `liveEvents` calls.
    pub fn live_events(&self) -> LiveEvents<'_> {
        LiveEvents { client: self }
    }

    /// The `liveStreams` calls.
    pub fn live_streams(&self) -> LiveStreams<'_> {
        LiveStreams { client: self }
    }

    /// The `operations` calls.
    pub fn operations(&self) -> Operations<'_> {
        Operations { client: self }
    }

    /// The `renditions` calls.
    pub fn renditions(&self) -> Renditions<'_> {
        Renditions { client: self }
    }

    /// The `screenings` calls.
    pub fn screenings(&self) -> Screenings<'_> {
        Screenings { client: self }
    }

    /// The `search` calls.
    pub fn search(&self) -> Search<'_> {
        Search { client: self }
    }

    /// The `stats` calls.
    pub fn stats(&self) -> Stats<'_> {
        Stats { client: self }
    }

    /// The `team` calls.
    pub fn team(&self) -> Team<'_> {
        Team { client: self }
    }

    /// The `testAccounts` calls.
    pub fn test_accounts(&self) -> TestAccounts<'_> {
        TestAccounts { client: self }
    }

    /// The `uploads` calls.
    pub fn uploads(&self) -> Uploads<'_> {
        Uploads { client: self }
    }

    /// The `videos` calls.
    pub fn videos(&self) -> Videos<'_> {
        Videos { client: self }
    }

    /// The `viewers` calls.
    pub fn viewers(&self) -> Viewers<'_> {
        Viewers { client: self }
    }

    /// The `webhookEndpoints` calls.
    pub fn webhook_endpoints(&self) -> WebhookEndpoints<'_> {
        WebhookEndpoints { client: self }
    }
}

/// The `apiTokens` calls, from [`Client::api_tokens`].
#[derive(Debug, Clone, Copy)]
pub struct ApiTokens<'a> {
    pub(crate) client: &'a Client,
}

impl ApiTokens<'_> {
    /// Revoke an API token
    ///
    /// Deletes one of your tokens. A token that isn't yours, or doesn't exist, returns 404.
    /// Returns no content.
    pub async fn revoke(&self, token_id: &str) -> Result<(), Error> {
        self.client.send(ApiRequest::new("DELETE", format!("/team/tokens/{}", enc(token_id)))).await.map(|_| ())
    }

    /// List API tokens
    ///
    /// Returns your tokens with their id, name, abilities and timestamps. The token value itself
    /// is never included.
    pub async fn list(&self) -> Result<Vec<models::ApiToken>, Error> {
        self.client.send(ApiRequest::new("GET", "/team/tokens".to_owned())).await?.many()
    }
}

/// The `assets` calls, from [`Client::assets`].
#[derive(Debug, Clone, Copy)]
pub struct Assets<'a> {
    pub(crate) client: &'a Client,
}

impl Assets<'_> {
    /// Delete a caption Asset
    ///
    /// Removes a caption track and its stored file. Only captions can be deleted here, so any
    /// other Asset returns 404. While a replacement Source is still being processed you can get
    /// a 409: try again when the Video is ready. Returns no content.
    pub async fn delete(&self, asset_id: &str) -> Result<(), Error> {
        self.client.send(ApiRequest::new("DELETE", format!("/assets/{}", enc(asset_id)))).await.map(|_| ())
    }

    /// Read one Asset
    ///
    /// Returns a single Asset as a JSON:API resource. You can read it when you can view its
    /// Video.
    pub async fn get(&self, asset_id: &str) -> Result<models::Asset, Error> {
        self.client.send(ApiRequest::new("GET", format!("/assets/{}", enc(asset_id)))).await?.one()
    }

    /// Correct a caption track in place
    ///
    /// Replaces a caption's text with the uploaded WebVTT or SubRip correction, saved as a new
    /// version of the file, and marks the caption as edited. The caption keeps its origin and,
    /// for a translation, its translation details. A later regeneration or re-translation
    /// leaves an edited caption alone unless you send `force`. Only captions can be edited, so
    /// any other Asset returns 404. While a replacement Source is still being processed you can
    /// get a 409: try again when the Video is ready. Returns the updated resource.
    pub async fn update(&self, asset_id: &str, body: &EditCaption) -> Result<models::Asset, Error> {
        self.client
            .send(ApiRequest::new("PUT", format!("/assets/{}", enc(asset_id))).multipart(body.to_form()))
            .await?
            .one()
    }

    /// List a Video's assets
    ///
    /// Returns the Video's images, sidecar files and caption tracks as a JSON:API collection.
    /// You can list them when you can view the Video.
    pub async fn for_video(&self, video_id: &str) -> Result<Vec<models::Asset>, Error> {
        self.client.send(ApiRequest::new("GET", format!("/videos/{}/assets", enc(video_id)))).await?.many()
    }

    /// Upload a caption track
    ///
    /// Stores a WebVTT or SubRip file you wrote as a caption Asset on the Video and returns the
    /// created resource. SubRip is converted to WebVTT. A later caption regeneration or
    /// re-translation never replaces an uploaded caption. While a replacement Source is still
    /// being processed you can get a 409: try again when the Video is ready.
    pub async fn attach(&self, video_id: &str, body: &CreateCaption) -> Result<models::Asset, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/videos/{}/assets", enc(video_id))).multipart(body.to_form()))
            .await?
            .one()
    }
}

/// The `audioTracks` calls, from [`Client::audio_tracks`].
#[derive(Debug, Clone, Copy)]
pub struct AudioTracks<'a> {
    pub(crate) client: &'a Client,
}

impl AudioTracks<'_> {
    /// Relabel an audio track
    ///
    /// Updates the track's display `label`, its `language`, or both. Leave a field out to keep
    /// it, or send null to clear it. The fields that identify the track (`key`,
    /// `source_stream_index`, `is_primary`) can't be changed, and the track's playable audio
    /// and other files stay where they are. Returns the updated resource.
    pub async fn update(&self, audio_track_id: &str, body: &AudioTrackRelabel) -> Result<models::AudioTrack, Error> {
        self.client
            .send(ApiRequest::new("PATCH", format!("/audio-tracks/{}", enc(audio_track_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// Finalize a standalone-audio Upload Session
    ///
    /// Completes the upload and checks that the audio is about as long as the Video. It then
    /// creates the new audio track and starts encoding it. Returns the new track, which becomes
    /// playable once its Rendition is Ready.
    pub async fn finalize_upload(
        &self,
        video_id: &str,
        upload_session_id: &str,
        body: &FinalizeAudioTrackUpload,
    ) -> Result<models::AudioTrack, Error> {
        self.client
            .send(
                ApiRequest::new(
                    "POST",
                    format!("/videos/{}/audio-track-uploads/{}/finalize", enc(video_id), enc(upload_session_id)),
                )
                .json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// Start a standalone-audio Upload Session for a Video
    ///
    /// Creates a multipart Upload Session for an extra audio file on the Video and returns it
    /// with presigned URLs for uploading the parts. The audio counts toward your storage quota.
    /// When it doesn't fit, the 402 carries the same cost estimate as a Source upload.
    pub async fn create_upload(
        &self,
        video_id: &str,
        body: &CreateAudioTrackUpload,
    ) -> Result<models::UploadSession, Error> {
        self.client
            .send(
                ApiRequest::new("POST", format!("/videos/{}/audio-track-uploads", enc(video_id))).json(body.to_wire()),
            )
            .await?
            .one()
    }
}

/// The `capabilities` calls, from [`Client::capabilities`].
#[derive(Debug, Clone, Copy)]
pub struct Capabilities<'a> {
    pub(crate) client: &'a Client,
}

impl Capabilities<'_> {
    /// List capabilities
    ///
    /// Returns the actions the authenticated caller can perform and what each costs,
    /// filtered to the caller's token abilities and plan. Only a Video lists its actions: compare
    /// the `name` of each entry in `actions` with the Video's `meta.available_actions` to confirm
    /// both that you may perform an action and that the Video is in a state where it can run.
    /// `plan` says whether your Plan has webinars (Live events) and the Studio. For a test
    /// account's key, `test_account` gives `expires_at`, when the account is deleted, and
    /// `claim_url`, the link a person opens to keep it; for any other key it is null. The answer
    /// is one resource, and its id is your Team's id.
    pub async fn list(&self) -> Result<models::Capability, Error> {
        self.client.send(ApiRequest::new("GET", "/capabilities".to_owned())).await?.one()
    }
}

/// The `exports` calls, from [`Client::exports`].
#[derive(Debug, Clone, Copy)]
pub struct Exports<'a> {
    pub(crate) client: &'a Client,
}

impl Exports<'_> {
    /// Poll a whole-library Export
    ///
    /// Returns the Export's status and counts. The counts are as built: the files of a Video
    /// deleted or taken down since are left out of the lists but still counted. Its statuses have the same names as an
    /// Operation's. Once the Export has succeeded, its `manifest` attribute holds the list of
    /// download URLs. They are signed again on every poll, so poll again to replace an expired URL. An
    /// Export you don't own returns the same 404 as one that doesn't exist.
    pub async fn get(&self, export_id: &str) -> Result<models::ExportOperation, Error> {
        self.client.send(ApiRequest::new("GET", format!("/exports/{}", enc(export_id)))).await?.one()
    }

    /// Start a whole-library export
    ///
    /// Starts an Export of every Video in your Team in the background and returns the Export. A
    /// Video staff have taken down is left out. Poll
    /// `GET /exports/{export}` until it has succeeded or failed; the Operations endpoint doesn't
    /// serve exports. The Source and any Assets a person uploaded are always included. Pass
    /// `tiers` to add Renditions and generated Assets, which can be rebuilt from the Source.
    pub async fn create(&self, body: &CreateExport) -> Result<models::ExportOperation, Error> {
        self.client.send(ApiRequest::new("POST", "/exports".to_owned()).json(body.to_wire())).await?.one()
    }

    /// Export a single Video as a list of presigned download URLs
    ///
    /// Answers straight away with a presigned download URL for each of the Video's files. The
    /// Source and any Assets a person uploaded are always included. Renditions and generated
    /// Assets can be rebuilt from the Source, so they are included only when you ask with
    /// `?tiers=renditions,assets`. A Video you don't own returns the same 404 as one that
    /// doesn't exist. A Video staff have taken down returns 409 until they lift the takedown.
    pub async fn manifest_for_video(&self, video_id: &str) -> Result<models::ExportManifest, Error> {
        self.client.send(ApiRequest::new("GET", format!("/videos/{}/export", enc(video_id)))).await?.one()
    }

    /// Export a single Video as a list of presigned download URLs
    ///
    /// Answers straight away with a presigned download URL for each of the Video's files. The
    /// Source and any Assets a person uploaded are always included. Renditions and generated
    /// Assets can be rebuilt from the Source, so they are included only when you ask with
    /// `?tiers=renditions,assets`. A Video you don't own returns the same 404 as one that
    /// doesn't exist. A Video staff have taken down returns 409 until they lift the takedown.
    ///
    /// Takes filters.
    pub async fn manifest_for_video_with(
        &self,
        video_id: &str,
        query: &ExportsManifestForVideoQuery,
    ) -> Result<models::ExportManifest, Error> {
        self.client
            .send(ApiRequest::new("GET", format!("/videos/{}/export", enc(video_id))).query(query.to_query()))
            .await?
            .one()
    }
}

/// The `fieldSchemas` calls, from [`Client::field_schemas`].
#[derive(Debug, Clone, Copy)]
pub struct FieldSchemas<'a> {
    pub(crate) client: &'a Client,
}

impl FieldSchemas<'_> {
    /// List field schemas
    ///
    /// Returns your Team's field schemas, sorted by name. A field schema names the custom fields
    /// a Video or a Live Stream can hold and the kind of value each one takes. The list is not
    /// paginated and field schemas can't be changed through the API.
    pub async fn list(&self) -> Result<Vec<models::FieldSchema>, Error> {
        self.client.send(ApiRequest::new("GET", "/field-schemas".to_owned())).await?.many()
    }
}

/// The `folders` calls, from [`Client::folders`].
#[derive(Debug, Clone, Copy)]
pub struct Folders<'a> {
    pub(crate) client: &'a Client,
}

impl Folders<'_> {
    /// Revoke a Folder share link
    ///
    /// The link stops working at once for every Video under the Folder. People already watching
    /// are cut off when their current playlist expires. Revoking a link twice is harmless. A
    /// watch link id returns 403; revoke it through `DELETE /watch-links/{watchLink}`. Returns no
    /// content.
    pub async fn revoke_share_link(&self, share_link_id: &str) -> Result<(), Error> {
        self.client
            .send(ApiRequest::new("DELETE", format!("/folder-share-links/{}", enc(share_link_id))))
            .await
            .map(|_| ())
    }

    /// Change a Folder share link
    ///
    /// Turns `allows_download` on or off for a link that was already sent. The link's address stays
    /// the same and is not in the answer. After it is turned off, a download address that someone
    /// already got works for up to 24 hours. Turning it on needs a paid plan. A revoked or expired
    /// link answers 409. A watch link id answers 403; change it through
    /// `PATCH /watch-links/{watchLink}`.
    pub async fn update_share_link(
        &self,
        share_link_id: &str,
        body: &AllowsDownload,
    ) -> Result<models::FolderShareLink, Error> {
        self.client
            .send(ApiRequest::new("PATCH", format!("/folder-share-links/{}", enc(share_link_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// Delete a Folder
    ///
    /// The Folders and Videos directly inside it move up to its parent, so nothing inside is
    /// deleted. A moved Folder whose name is already used there gets a number added, such as
    /// `drafts-2`. Returns no content.
    pub async fn delete(&self, folder_id: &str) -> Result<(), Error> {
        self.client.send(ApiRequest::new("DELETE", format!("/folders/{}", enc(folder_id)))).await.map(|_| ())
    }

    /// List Folders
    ///
    /// Returns a paginated, flat list of all your Team's Folders, ordered by name. Pass
    /// `filter\[parent_id\]` with a Folder id to list only the Folders directly inside it, or
    /// `filter\[parent_id\]=null` for the top level. Each Folder's `meta.videos_count` counts the
    /// Videos directly in it, not those in the Folders inside it.
    pub fn list(&self) -> ListStream<models::Folder> {
        list::pages(self.client.clone(), ApiRequest::new("GET", "/folders".to_owned()))
    }

    /// List Folders
    ///
    /// Returns a paginated, flat list of all your Team's Folders, ordered by name. Pass
    /// `filter\[parent_id\]` with a Folder id to list only the Folders directly inside it, or
    /// `filter\[parent_id\]=null` for the top level. Each Folder's `meta.videos_count` counts the
    /// Videos directly in it, not those in the Folders inside it.
    ///
    /// Takes filters.
    pub fn list_with(&self, query: &FoldersListQuery) -> ListStream<models::Folder> {
        list::pages(self.client.clone(), ApiRequest::new("GET", "/folders".to_owned()).query(query.to_query()))
    }

    /// Move a Folder
    ///
    /// Moves the Folder, with everything inside it, under another of your Folders, or to the
    /// top level when `parent_id` is null. Moving a Folder inside itself or one of its own
    /// Folders, or next to a Folder with the same name, returns 422.
    pub async fn r#move(&self, folder_id: &str, body: &MoveFolder) -> Result<models::Folder, Error> {
        self.client
            .send(ApiRequest::new("PATCH", format!("/folders/{}/parent", enc(folder_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// Move a Folder
    ///
    /// Moves the Folder, with everything inside it, under another of your Folders, or to the
    /// top level when `parent_id` is null. Moving a Folder inside itself or one of its own
    /// Folders, or next to a Folder with the same name, returns 422.
    ///
    /// Takes filters.
    pub async fn r#move_with(
        &self,
        folder_id: &str,
        query: &FoldersMoveQuery,
        body: &MoveFolder,
    ) -> Result<models::Folder, Error> {
        self.client
            .send(
                ApiRequest::new("PATCH", format!("/folders/{}/parent", enc(folder_id)))
                    .query(query.to_query())
                    .json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// List a Folder's share links
    ///
    /// Returns the Folder's share links that are still active, newest first. Revoked and expired
    /// links are left out. A listed link has no `url`: it is shown only once, when created.
    pub async fn share_links(&self, folder_id: &str) -> Result<Vec<models::FolderShareLink>, Error> {
        self.client.send(ApiRequest::new("GET", format!("/folders/{}/share-links", enc(folder_id)))).await?.many()
    }

    /// Create a Folder share link
    ///
    /// Creates a link that lets anyone who has it watch every Video in this Folder and in the
    /// Folders inside it, without signing in. Videos moved in or out later are covered or not
    /// from that moment. `expiry` is one of `1h`, `24h`, `7d`, `30d` or `none`. The response is
    /// the only time the link's `url` is shown, because the server keeps only a hash of it.
    pub async fn create_share_link(
        &self,
        folder_id: &str,
        body: &CreateFolderShareLink,
    ) -> Result<models::CreatedFolderShareLink, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/folders/{}/share-links", enc(folder_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// Retrieve a Folder
    ///
    /// Returns the Folder. Use `include=subfolders,videos` to get the Folders and Videos
    /// directly inside it. Each included list holds at most 100: Subfolders ordered by name,
    /// Videos newest first. The Folder's own `meta.subfolders_count` and `meta.videos_count` always give the full
    /// counts, so a count above 100 means the list was cut short. For the full set, page through
    /// `GET /v1/folders?filter\[parent_id\]=` and `GET /v1/videos?filter\[folder_id\]=` with this
    /// Folder's id. `include` accepts only `parent`, `subfolders` and `videos`; a nested include
    /// such as `subfolders.videos` returns 422.
    pub async fn get(&self, folder_id: &str) -> Result<models::Folder, Error> {
        self.client.send(ApiRequest::new("GET", format!("/folders/{}", enc(folder_id)))).await?.one()
    }

    /// Retrieve a Folder
    ///
    /// Returns the Folder. Use `include=subfolders,videos` to get the Folders and Videos
    /// directly inside it. Each included list holds at most 100: Subfolders ordered by name,
    /// Videos newest first. The Folder's own `meta.subfolders_count` and `meta.videos_count` always give the full
    /// counts, so a count above 100 means the list was cut short. For the full set, page through
    /// `GET /v1/folders?filter\[parent_id\]=` and `GET /v1/videos?filter\[folder_id\]=` with this
    /// Folder's id. `include` accepts only `parent`, `subfolders` and `videos`; a nested include
    /// such as `subfolders.videos` returns 422.
    ///
    /// Takes filters.
    pub async fn get_with(&self, folder_id: &str, query: &FoldersGetQuery) -> Result<models::Folder, Error> {
        self.client
            .send(ApiRequest::new("GET", format!("/folders/{}", enc(folder_id))).query(query.to_query()))
            .await?
            .one()
    }

    /// Create a Folder
    ///
    /// Creates a Folder at the top level, or inside `parent_id`. The name is normalized to
    /// lowercase words joined by hyphens. If a Folder with that name already exists in the
    /// same place, it is returned with 200 instead of a new one with 201.
    pub async fn create(&self, body: &CreateFolder) -> Result<models::Folder, Error> {
        self.client.send(ApiRequest::new("POST", "/folders".to_owned()).json(body.to_wire())).await?.one()
    }

    /// Create a Folder
    ///
    /// Creates a Folder at the top level, or inside `parent_id`. The name is normalized to
    /// lowercase words joined by hyphens. If a Folder with that name already exists in the
    /// same place, it is returned with 200 instead of a new one with 201.
    ///
    /// Takes filters.
    pub async fn create_with(&self, query: &FoldersCreateQuery, body: &CreateFolder) -> Result<models::Folder, Error> {
        self.client
            .send(ApiRequest::new("POST", "/folders".to_owned()).query(query.to_query()).json(body.to_wire()))
            .await?
            .one()
    }

    /// Rename a Folder
    ///
    /// The new name is normalized the same way as on create. A name another Folder in the same
    /// place already has returns 422.
    pub async fn update(&self, folder_id: &str, body: &RenameFolder) -> Result<models::Folder, Error> {
        self.client
            .send(ApiRequest::new("PATCH", format!("/folders/{}", enc(folder_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// Rename a Folder
    ///
    /// The new name is normalized the same way as on create. A name another Folder in the same
    /// place already has returns 422.
    ///
    /// Takes filters.
    pub async fn update_with(
        &self,
        folder_id: &str,
        query: &FoldersUpdateQuery,
        body: &RenameFolder,
    ) -> Result<models::Folder, Error> {
        self.client
            .send(
                ApiRequest::new("PATCH", format!("/folders/{}", enc(folder_id)))
                    .query(query.to_query())
                    .json(body.to_wire()),
            )
            .await?
            .one()
    }
}

/// The `imports` calls, from [`Client::imports`].
#[derive(Debug, Clone, Copy)]
pub struct Imports<'a> {
    pub(crate) client: &'a Client,
}

impl Imports<'_> {
    /// Retry an Import
    ///
    /// Fetches again the files of a finished Import that failed. Files that already became a
    /// Video are not fetched or billed twice. An Import that is still running is returned as it
    /// is. Poll `GET /imports/{import}` until it has succeeded or failed.
    pub async fn retry(&self, import_id: &str) -> Result<models::ImportOperation, Error> {
        self.client.send(ApiRequest::new("POST", format!("/imports/{}/retry", enc(import_id)))).await?.one()
    }

    /// Poll an Import
    ///
    /// Returns the Import's status and the progress of each file it fetches. Its statuses have
    /// the same names as an Operation's. Another Team's Import returns the same 404 as one
    /// that doesn't exist.
    pub async fn get(&self, import_id: &str) -> Result<models::ImportOperation, Error> {
        self.client.send(ApiRequest::new("GET", format!("/imports/{}", enc(import_id)))).await?.one()
    }

    /// Create a Video from a caller-controlled URL
    ///
    /// Starts fetching the file at the URL in the background, and returns the Import. Poll
    /// `GET /imports/{import}` until it has succeeded or failed; the Operations
    /// endpoint doesn't serve imports.
    pub async fn create_from_url(&self, body: &CreateImport) -> Result<models::ImportOperation, Error> {
        self.client.send(ApiRequest::new("POST", "/imports".to_owned()).json(body.to_wire())).await?.one()
    }
}

/// The `liveEvents` calls, from [`Client::live_events`].
#[derive(Debug, Clone, Copy)]
pub struct LiveEvents<'a> {
    pub(crate) client: &'a Client,
}

impl LiveEvents<'_> {
    /// Cancel a Live Event
    ///
    /// Calls off an event before it airs and releases its booking. It then reads as `cancelled`. An
    /// event that is already live or over, or whose booking can't be released, is a 409.
    pub async fn cancel(&self, live_event_id: &str) -> Result<models::LiveEvent, Error> {
        self.client.send(ApiRequest::new("POST", format!("/live-events/{}/cancel", enc(live_event_id)))).await?.one()
    }

    /// Remove a file
    ///
    /// Deletes the file and takes it out of the viewers' list, also after the event. Links to it that
    /// viewers already opened stop working too. Returns no content.
    pub async fn delete_file(&self, live_event_id: &str, event_file_id: &str) -> Result<(), Error> {
        self.client
            .send(ApiRequest::new(
                "DELETE",
                format!("/live-events/{}/files/{}", enc(live_event_id), enc(event_file_id)),
            ))
            .await
            .map(|_| ())
    }

    /// List a Live Event's files
    ///
    /// Returns every file of the event in one answer, oldest first: the shared ones, and the
    /// prepared ones that viewers cannot see yet. Each has the number of times viewers opened it.
    pub async fn files(&self, live_event_id: &str) -> Result<Vec<models::EventFile>, Error> {
        self.client.send(ApiRequest::new("GET", format!("/live-events/{}/files", enc(live_event_id)))).await?.many()
    }

    /// Share a file
    ///
    /// Shows a prepared file to the event's viewers, who get a notice with the file's name and find
    /// it in the Files tab. This works from the moment the event goes live: before that it is a 409
    /// with the code `live_event_not_live`. After the event it works too: viewers find the file
    /// beside the replay, or on the ended page when there is no replay, and get no notice. Once the
    /// replay is deleted, viewers can no longer have files, and sharing is a 409 with the code
    /// `conflict`. A shared file cannot be hidden again, only removed.
    /// Sharing it twice changes nothing and sends no second notice.
    pub async fn share_file(&self, live_event_id: &str, event_file_id: &str) -> Result<models::EventFile, Error> {
        self.client
            .send(ApiRequest::new(
                "POST",
                format!("/live-events/{}/files/{}/share", enc(live_event_id), enc(event_file_id)),
            ))
            .await?
            .one()
    }

    /// Add a file
    ///
    /// Uploads a PDF of at most 20 MB, as `multipart/form-data`. An event can have 10 files. Before
    /// the event is live the file is prepared, and viewers see it once you share it. While the event
    /// is live it is shared straight away, and viewers get a notice. After the event it is shared
    /// straight away too, beside the replay, and nobody gets a notice. Once the replay is deleted,
    /// viewers can no longer have files, and an added file stays prepared. The file is checked for
    /// viruses before it is saved. When files cannot be checked, the answer is a 503 with the code
    /// `event_file_check_unavailable`: send the same request again after the `Retry-After` delay.
    pub async fn add_file(&self, live_event_id: &str, body: &UploadEventFile) -> Result<models::EventFile, Error> {
        self.client
            .send(
                ApiRequest::new("POST", format!("/live-events/{}/files", enc(live_event_id))).multipart(body.to_form()),
            )
            .await?
            .one()
    }

    /// Replace a file
    ///
    /// Puts another PDF in the place of this one, with the same limits and virus check as adding.
    /// The file keeps its id, its place in the list, whether it is shared and its open count.
    /// Viewers get no new notice, and the next time they open the file they get the new version.
    /// A link to the old version that a viewer has just opened works for a few more minutes.
    pub async fn replace_file(
        &self,
        live_event_id: &str,
        event_file_id: &str,
        body: &UploadEventFile,
    ) -> Result<models::EventFile, Error> {
        self.client
            .send(
                ApiRequest::new("PUT", format!("/live-events/{}/files/{}", enc(live_event_id), enc(event_file_id)))
                    .multipart(body.to_form()),
            )
            .await?
            .one()
    }

    /// List the caller's Live Events
    ///
    /// Returns your Team's live events in cursor pages, latest start first, in every state and
    /// from every source: your encoder, a meeting, the Studio or a Video. Pass `filter\[state\]` for
    /// one state, and `filter\[from\]` and `filter\[to\]` for the events that start in a range of UTC
    /// days. Each event names the Live Stream it goes live on.
    pub fn list(&self) -> ListStream<models::LiveEvent> {
        list::cursor(self.client.clone(), ApiRequest::new("GET", "/live-events".to_owned()))
    }

    /// List the caller's Live Events
    ///
    /// Returns your Team's live events in cursor pages, latest start first, in every state and
    /// from every source: your encoder, a meeting, the Studio or a Video. Pass `filter\[state\]` for
    /// one state, and `filter\[from\]` and `filter\[to\]` for the events that start in a range of UTC
    /// days. Each event names the Live Stream it goes live on.
    ///
    /// Takes filters.
    pub fn list_with(&self, query: &LiveEventsListQuery) -> ListStream<models::LiveEvent> {
        list::cursor(self.client.clone(), ApiRequest::new("GET", "/live-events".to_owned()).query(query.to_query()))
    }

    /// Remove a registration
    ///
    /// Takes the person off the event, however they registered. Their join link stops working and
    /// they get no more reminders. Before the event starts, Lakeview emails them that their
    /// registration is cancelled, unless they were added with `"notify": false`. They can register
    /// again, on the same registration. When that one has an `external_id`, only the person signed in
    /// on your site gets it back, and adding their email here makes a new registration. A person the
    /// host removed from the room stays, and so does, once the event is live, a person who has opened
    /// the room: that is a 409. Returns no content.
    pub async fn delete_registration(&self, live_event_id: &str, registration_id: &str) -> Result<(), Error> {
        self.client
            .send(ApiRequest::new(
                "DELETE",
                format!("/live-events/{}/registrations/{}", enc(live_event_id), enc(registration_id)),
            ))
            .await
            .map(|_| ())
    }

    /// List a Live Event's registrations
    ///
    /// Returns the people signed up for the event in cursor pages, oldest first, each with their
    /// attendance: whether they attended, when they first joined and how many
    /// minutes they watched while it was live.
    pub fn registrations(&self, live_event_id: &str) -> ListStream<models::LiveEventRegistration> {
        list::cursor(
            self.client.clone(),
            ApiRequest::new("GET", format!("/live-events/{}/registrations", enc(live_event_id))),
        )
    }

    /// Send a registrant their link again
    ///
    /// Emails the person the confirmation again, with the same join link, to the address on the
    /// registration. Works once a minute for each person: sooner is a 429. A person added with
    /// `"notify": false`, and an event nobody can join any more, are a 409. Returns no content.
    pub async fn send_registration_link(&self, live_event_id: &str, registration_id: &str) -> Result<(), Error> {
        self.client
            .send(ApiRequest::new(
                "POST",
                format!("/live-events/{}/registrations/{}/link", enc(live_event_id), enc(registration_id)),
            ))
            .await
            .map(|_| ())
    }

    /// Read a registration
    ///
    /// Returns the person and their attendance. Their join link is shown only when they are added.
    pub async fn get_registration(
        &self,
        live_event_id: &str,
        registration_id: &str,
    ) -> Result<models::LiveEventRegistration, Error> {
        self.client
            .send(ApiRequest::new(
                "GET",
                format!("/live-events/{}/registrations/{}", enc(live_event_id), enc(registration_id)),
            ))
            .await?
            .one()
    }

    /// Add a registration
    ///
    /// Signs a person up for the event and returns their join link. Lakeview emails them the
    /// confirmation and the reminders before the start, as it does for the sign-up page, unless
    /// you send `"notify": false`. Adding an email already signed up returns that registration
    /// with a 200 and sends nothing. An event that has reached its `registration_limit`, is open to everyone, that people join with an
    /// SSO login, or that is cancelled or over is a 409. So is an event that repeats, from two
    /// minutes before its start.
    pub async fn create_registration(
        &self,
        live_event_id: &str,
        body: &AddLiveEventRegistration,
    ) -> Result<models::AddedLiveEventRegistration, Error> {
        self.client
            .send(
                ApiRequest::new("POST", format!("/live-events/{}/registrations", enc(live_event_id)))
                    .json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// Reschedule a Live Event
    ///
    /// Moves a scheduled event to a new start, or changes its planned length: send the start it
    /// has with a new `planned_minutes`. The event's `live_stream_id` can change, so read it again from the answer. An event
    /// that is no longer scheduled, or whose booking can't move, is a 409.
    pub async fn reschedule(
        &self,
        live_event_id: &str,
        body: &RescheduleLiveEvent,
    ) -> Result<models::LiveEvent, Error> {
        self.client
            .send(
                ApiRequest::new("POST", format!("/live-events/{}/reschedule", enc(live_event_id))).json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// Read a Live Event
    ///
    /// Returns the event: its state, its times, the page you send people to, the Live Stream it
    /// goes live on and, once it has one, the Video of its replay. Poll this to follow an event.
    /// An event of another Team is a 404.
    pub async fn get(&self, live_event_id: &str) -> Result<models::LiveEvent, Error> {
        self.client.send(ApiRequest::new("GET", format!("/live-events/{}", enc(live_event_id)))).await?.one()
    }

    /// Create a Live Event
    ///
    /// Schedules an event that goes live from your encoder, a meeting, the Studio or a ready Video,
    /// the same event the app makes, and it shows in Live like one made there. An `encoder` event
    /// comes back with `ingest` in its attributes, the server address and stream key for your
    /// encoder; this is the only time the stream key is shown. Go live and end with the calls of the event's
    /// `live_stream_id`. A new event starts with a sign-up form on its page (`registration_mode`
    /// `form`), or with single sign-on when that is the Team's default; change it by updating
    /// the event. A plan without webinars gets the `feature_not_on_plan` error.
    pub async fn create(&self, body: &StoreLiveEvent) -> Result<models::LiveEvent, Error> {
        self.client.send(ApiRequest::new("POST", "/live-events".to_owned()).json(body.to_wire())).await?.one()
    }

    /// Revoke the Studio guest link
    ///
    /// Turns off the event's guest link, so nobody new can join through it. A guest already in
    /// the Studio stays until they leave; one who has not joined yet is turned away. An event that
    /// is not a Studio event is a 409.
    pub async fn revoke_guest_link(&self, live_event_id: &str) -> Result<(), Error> {
        self.client
            .send(ApiRequest::new("DELETE", format!("/live-events/{}/studio/guest-link", enc(live_event_id))))
            .await
            .map(|_| ())
    }

    /// Make a Studio guest link
    ///
    /// Makes a new link a guest opens to join a Studio event backstage, with no account, and turns
    /// off the link before it: an event has one link that works at a time. The plan's limit on
    /// guests on the Stage still holds. An event that is not a Studio event is a 409.
    pub async fn create_guest_link(&self, live_event_id: &str) -> Result<models::StudioGuestLink, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/live-events/{}/studio/guest-link", enc(live_event_id))))
            .await?
            .one()
    }

    /// Edit a Live Event
    ///
    /// Changes a scheduled event's title, description, how people register, how many can, and which
    /// room features are on. Fields left out keep their value. Once someone has registered, how they
    /// register can no longer change. A `video` event takes its room setup from the event whose
    /// replay it plays, so only its `title` and `registration_limit` change here. An event that is
    /// no longer scheduled is a 409, unless you send `registration_limit` on its own.
    pub async fn update(&self, live_event_id: &str, body: &UpdateLiveEvent) -> Result<models::LiveEvent, Error> {
        self.client
            .send(ApiRequest::new("PATCH", format!("/live-events/{}", enc(live_event_id))).json(body.to_wire()))
            .await?
            .one()
    }
}

/// The `liveStreams` calls, from [`Client::live_streams`].
#[derive(Debug, Clone, Copy)]
pub struct LiveStreams<'a> {
    pub(crate) client: &'a Client,
}

impl LiveStreams<'_> {
    /// Update a Live Stream's custom fields
    ///
    /// Replaces the Live Stream's custom field values, and moves it to another field schema when
    /// you send `field_schema_id`. The replay starts with what is saved here. Values sent while
    /// the team has no field schema return a 422.
    pub async fn update_custom_fields(
        &self,
        live_stream_id: &str,
        body: &UpdateLiveStreamCustomFields,
    ) -> Result<models::LiveStream, Error> {
        self.client
            .send(
                ApiRequest::new("PUT", format!("/live-streams/{}/custom-fields", enc(live_stream_id)))
                    .json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// End or cancel a Live Stream
    ///
    /// Ends a `live` stream, or cancels a `scheduled` or `prep` stream that never went live. For a
    /// meeting stream, it also removes the bot. A stream that went live with `dvr_mode` on is archived
    /// into a Video shortly after it ends. Ending a stream that has already ended returns it unchanged.
    pub async fn end(&self, live_stream_id: &str) -> Result<models::LiveStream, Error> {
        self.client.send(ApiRequest::new("POST", format!("/live-streams/{}/end", enc(live_stream_id)))).await?.one()
    }

    /// Go Live
    ///
    /// Moves a stream from `prep` to `live`, which makes the audience playlist available. A stream
    /// that isn't in `prep` returns a 409.
    pub async fn go_live(&self, live_stream_id: &str) -> Result<models::LiveStream, Error> {
        self.client.send(ApiRequest::new("POST", format!("/live-streams/{}/go-live", enc(live_stream_id)))).await?.one()
    }

    /// Get a host-preview grant for a Live Stream
    ///
    /// Returns a grant, as a JSON:API resource, that lives 120 seconds and works once. Your host page POSTs it as
    /// `{"token": "\<grant>"}` to `pass_url` and gets a live pass back. The preview takes no realtime
    /// seat and is never counted. The swap works only from a browser page whose `Origin` is one of
    /// the stream's allowed sites, so a server-side swap is refused. Ask for a new grant before
    /// each swap, and again before the live pass expires. An ended stream returns a 409.
    pub async fn host_preview_grant(&self, live_stream_id: &str) -> Result<models::LiveHostPreviewGrant, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/live-streams/{}/host-preview-grant", enc(live_stream_id))))
            .await?
            .one()
    }

    /// List the caller's Live Streams
    ///
    /// Returns a paginated list of the Acting Team's live streams, most recent first, as a
    /// JSON:API collection spanning scheduled, active, ended, and archived streams.
    pub fn list(&self) -> ListStream<models::LiveStream> {
        list::pages(self.client.clone(), ApiRequest::new("GET", "/live-streams".to_owned()))
    }

    /// Bring a meeting live
    ///
    /// With `now`, it reserves the stream, sets up the Meeting Bridge and sends the bot into the
    /// meeting. With `scheduled`, it books the stream, holding room on a live server for its time,
    /// and has the bot join at the start time. A booking with no room at that time is refused at
    /// once. The stream key is never returned, because only the bot uses it. When the stream can't
    /// be reserved, you get the same status the dashboard returns. When the meeting provider can't
    /// start the bot, you get a 502 with `live_bridge_dispatch_failed`.
    pub async fn meeting(&self, body: &CreateMeetingBridge) -> Result<models::LiveStream, Error> {
        self.client.send(ApiRequest::new("POST", "/live-streams/meeting".to_owned()).json(body.to_wire())).await?.one()
    }

    /// Say a Live Stream gets no recording
    ///
    /// For an ended stream without DVR whose recording comes from outside Lakeview, such as a
    /// Studio stream: no recording will come, so the library shows No recording at once
    /// instead of waiting for one. Saying it again changes nothing, and a recording set later still
    /// counts. A stream that has not ended returns a 409.
    pub async fn mark_no_recording(&self, live_stream_id: &str) -> Result<models::LiveStream, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/live-streams/{}/no-recording", enc(live_stream_id))))
            .await?
            .one()
    }

    /// Fetch playback credentials for a Live Stream
    ///
    /// Creates a short-lived URL for the audience playlist, with a Playback Token in its path, and
    /// returns it as a JSON:API resource. The URL is there while the stream is live. A `normal` stream also keeps it for a
    /// short time after it ends so viewers can reach the end. At any other time `playable` is false and the URL is null. The
    /// URL expires after 20 minutes; call this endpoint again for a fresh one.
    pub async fn playback(&self, live_stream_id: &str) -> Result<models::LivePlayback, Error> {
        self.client.send(ApiRequest::new("GET", format!("/live-streams/{}/playback", enc(live_stream_id)))).await?.one()
    }

    /// Fetch playback credentials for a Live Stream
    ///
    /// Creates a short-lived URL for the audience playlist, with a Playback Token in its path, and
    /// returns it as a JSON:API resource. The URL is there while the stream is live. A `normal` stream also keeps it for a
    /// short time after it ends so viewers can reach the end. At any other time `playable` is false and the URL is null. The
    /// URL expires after 20 minutes; call this endpoint again for a fresh one.
    ///
    /// Takes filters.
    pub async fn playback_with(
        &self,
        live_stream_id: &str,
        query: &LiveStreamsPlaybackQuery,
    ) -> Result<models::LivePlayback, Error> {
        self.client
            .send(
                ApiRequest::new("GET", format!("/live-streams/{}/playback", enc(live_stream_id)))
                    .query(query.to_query()),
            )
            .await?
            .one()
    }

    /// Prepare now
    ///
    /// Asks Lakeview to prepare a scheduled stream's live server now instead of waiting for
    /// `preparation.prepares_at`, so the encoder can connect early. Read `preparation.state` on the stream until it
    /// is `ready`. Asking again is safe. A preparation that goes unused expires, and the stream
    /// then reads `not_prepared` until its normal time. A stream that starts in more than 4 hours, is not
    /// scheduled, has a feed, or runs on a server that prepares itself, returns a 409.
    pub async fn prepare(&self, live_stream_id: &str) -> Result<models::LiveStream, Error> {
        self.client.send(ApiRequest::new("POST", format!("/live-streams/{}/prepare", enc(live_stream_id)))).await?.one()
    }

    /// Set a Live Stream's recording
    ///
    /// Makes an uploaded Video the recording of an ended stream without DVR, such as a Studio
    /// stream. The stream's live viewing then counts under that Video, in its Viewer Rows
    /// and the live part of its Video Totals. A stream that has not ended returns a 409.
    pub async fn link_recording(
        &self,
        live_stream_id: &str,
        body: &LinkLiveStreamRecording,
    ) -> Result<models::LiveStream, Error> {
        self.client
            .send(
                ApiRequest::new("PUT", format!("/live-streams/{}/recording", enc(live_stream_id))).json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// Remove a restream destination
    ///
    /// A stream that Lakeview Engine sends stops going there within seconds, any other the next time
    /// its feed connects. Returns no content.
    pub async fn remove_restream_destination(
        &self,
        live_stream_id: &str,
        restream_destination_id: &str,
    ) -> Result<(), Error> {
        self.client
            .send(ApiRequest::new(
                "DELETE",
                format!("/live-streams/{}/restream-destinations/{}", enc(live_stream_id), enc(restream_destination_id)),
            ))
            .await
            .map(|_| ())
    }

    /// List a Live Stream's restream destinations
    ///
    /// Returns where else the stream's feed is pushed, oldest first. Stream keys are never shown.
    pub async fn restream_destinations(&self, live_stream_id: &str) -> Result<Vec<models::RestreamDestination>, Error> {
        self.client
            .send(ApiRequest::new("GET", format!("/live-streams/{}/restream-destinations", enc(live_stream_id))))
            .await?
            .many()
    }

    /// Add a restream destination
    ///
    /// Pushes the stream's feed to another platform too, such as LinkedIn, YouTube or Facebook.
    /// Every kind of live stream can have up to 5. A 6th is a 422, and so is a stream of a team with
    /// dedicated live machines, or of any team while Lakeview does not send live events on. A stream
    /// that Lakeview Engine sends takes the change within seconds, any other the next time its feed
    /// connects.
    pub async fn add_restream_destination(
        &self,
        live_stream_id: &str,
        body: &AddRestreamDestination,
    ) -> Result<models::RestreamDestination, Error> {
        self.client
            .send(
                ApiRequest::new("POST", format!("/live-streams/{}/restream-destinations", enc(live_stream_id)))
                    .json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// Change a restream destination
    ///
    /// Changes its label, its address or its stream key. Send only the fields that change. A
    /// stream that Lakeview Engine sends takes the change within seconds, any other the next time
    /// its feed connects.
    pub async fn change_restream_destination(
        &self,
        live_stream_id: &str,
        restream_destination_id: &str,
        body: &ChangeRestreamDestination,
    ) -> Result<models::RestreamDestination, Error> {
        self.client
            .send(
                ApiRequest::new(
                    "PATCH",
                    format!(
                        "/live-streams/{}/restream-destinations/{}",
                        enc(live_stream_id),
                        enc(restream_destination_id)
                    ),
                )
                .json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// Move a Live Stream's scheduled start
    ///
    /// Sets or clears when an encoder stream is planned to start, which the watch page shows as a
    /// countdown, and how long it is planned to run. Only before the stream goes live; a meeting
    /// stream returns a 422.
    pub async fn update_scheduled_start(
        &self,
        live_stream_id: &str,
        body: &UpdateLiveStreamScheduledStart,
    ) -> Result<models::LiveStream, Error> {
        self.client
            .send(
                ApiRequest::new("PUT", format!("/live-streams/{}/scheduled-start", enc(live_stream_id)))
                    .json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// Read a Live Stream
    ///
    /// Returns the live stream: its status and whether the feed is connected. A stream that streams
    /// a meeting also has the meeting bot's status. Once the stream is archived, it links to the
    /// Video that holds the recording. Poll this to follow a stream's status.
    pub async fn get(&self, live_stream_id: &str) -> Result<models::LiveStream, Error> {
        self.client.send(ApiRequest::new("GET", format!("/live-streams/{}", enc(live_stream_id)))).await?.one()
    }

    /// Reserve an encoder Live Stream
    ///
    /// Checks that your plan allows the stream and that there is capacity for it, then creates a
    /// stream key and returns the ingest credentials. This is the only response that shows the
    /// stream key. No capacity is a 503, a plan that doesn't allow it is a 402, and too many
    /// streams at once is a 409. The dashboard returns the same statuses.
    pub async fn reserve(&self, body: &ReserveLiveStream) -> Result<models::LiveStreamCredential, Error> {
        self.client.send(ApiRequest::new("POST", "/live-streams".to_owned()).json(body.to_wire())).await?.one()
    }
}

/// The `operations` calls, from [`Client::operations`].
#[derive(Debug, Clone, Copy)]
pub struct Operations<'a> {
    pub(crate) client: &'a Client,
}

impl Operations<'_> {
    /// Cancel an Operation
    ///
    /// Cancels the Engine Operation and returns its updated status.
    pub async fn cancel(&self, operation_id: &str) -> Result<models::Operation, Error> {
        self.client.send(ApiRequest::new("POST", format!("/operations/{}/cancel", enc(operation_id)))).await?.one()
    }

    /// Cancel an Operation
    ///
    /// Cancels the Engine Operation and returns its updated status.
    ///
    /// Takes filters.
    pub async fn cancel_with(
        &self,
        operation_id: &str,
        query: &OperationsCancelQuery,
    ) -> Result<models::Operation, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/operations/{}/cancel", enc(operation_id))).query(query.to_query()))
            .await?
            .one()
    }

    /// Poll an Operation
    ///
    /// Returns the Operation's status, progress, result or error, and how long to wait before
    /// polling again. Once it has finished, it also returns what the work cost.
    pub async fn get(&self, operation_id: &str) -> Result<models::Operation, Error> {
        self.client.send(ApiRequest::new("GET", format!("/operations/{}", enc(operation_id)))).await?.one()
    }

    /// Poll an Operation
    ///
    /// Returns the Operation's status, progress, result or error, and how long to wait before
    /// polling again. Once it has finished, it also returns what the work cost.
    ///
    /// Takes filters.
    pub async fn get_with(&self, operation_id: &str, query: &OperationsGetQuery) -> Result<models::Operation, Error> {
        self.client
            .send(ApiRequest::new("GET", format!("/operations/{}", enc(operation_id))).query(query.to_query()))
            .await?
            .one()
    }
}

/// The `renditions` calls, from [`Client::renditions`].
#[derive(Debug, Clone, Copy)]
pub struct Renditions<'a> {
    pub(crate) client: &'a Client,
}

impl Renditions<'_> {
    /// Read one Rendition
    ///
    /// Returns one HLS rendition as a JSON:API resource. You can read it when you can view its
    /// Video.
    pub async fn get(&self, rendition_id: &str) -> Result<models::Rendition, Error> {
        self.client.send(ApiRequest::new("GET", format!("/renditions/{}", enc(rendition_id)))).await?.one()
    }
}

/// The `screenings` calls, from [`Client::screenings`].
#[derive(Debug, Clone, Copy)]
pub struct Screenings<'a> {
    pub(crate) client: &'a Client,
}

impl Screenings<'_> {
    /// Cancel a Screening
    ///
    /// Stops a scheduled or playing Screening at once: new viewers are refused, and viewers already
    /// watching stop when their pass runs out. Cancelling it again is harmless. An ended Screening is
    /// a 409.
    pub async fn cancel(&self, screening_id: &str) -> Result<models::Screening, Error> {
        self.client.send(ApiRequest::new("POST", format!("/screenings/{}/cancel", enc(screening_id)))).await?.one()
    }

    /// List a Screening's HLS links
    ///
    /// Returns the playlist's or channel's HLS links that still play, newest first, each with its
    /// address. Revoked and expired links are left out.
    pub async fn hls_links(&self, screening_id: &str) -> Result<Vec<models::HlsLink>, Error> {
        self.client.send(ApiRequest::new("GET", format!("/screenings/{}/hls-links", enc(screening_id)))).await?.many()
    }

    /// Create an HLS link
    ///
    /// Creates an address an outside player plays the playlist or channel from, end to end, with
    /// no clock. `expiry` is one of `1h`, `24h`, `7d`, `30d` or `none`. A premiere has no HLS links
    /// (422). Revoke a link with `DELETE /watch-links/{watchLink}`.
    pub async fn create_hls_link(&self, screening_id: &str, body: &CreateHlsLink) -> Result<models::HlsLink, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/screenings/{}/hls-links", enc(screening_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// List the Team's Screenings
    ///
    /// Returns a paginated list of the Acting Team's Screenings, newest first: premieres, go-live-now
    /// Screenings and 24/7 channels, in every status.
    pub fn list(&self) -> ListStream<models::Screening> {
        list::pages(self.client.clone(), ApiRequest::new("GET", "/screenings".to_owned()))
    }

    /// Fetch playback details for a Screening
    ///
    /// Returns the address of the Stream Worker's pass and the Screening's id. A player POSTs
    /// `{"screening": "\<screening_id>", "viewer_ref": "\<your viewer id>"}` to `pass_url` and gets a
    /// pass for the Video playing now, with how far into it the clock is. Before the Screening starts
    /// the pass is refused as `not_started`, and after one that does not loop has ended, as `ended`.
    /// `viewer_ref` is optional; each one that plays gets its own Viewer Row on the Video it watched.
    /// A playlist has no clock and no pass: it answers 409, and plays through its HLS links.
    /// The Screening of an event that requires registration answers 403 `forbidden`: it plays only in
    /// the event's room, for people who registered. So does the Screening of an event that is embed
    /// only: it plays only in embeds on your team's allowed sites.
    pub async fn playback(&self, screening_id: &str) -> Result<models::ScreeningPlayback, Error> {
        self.client.send(ApiRequest::new("GET", format!("/screenings/{}/playback", enc(screening_id)))).await?.one()
    }

    /// Read a Screening
    ///
    /// Returns the Screening with its status and the Videos it plays. Poll this, or subscribe to
    /// the `screening.started` and `screening.ended` webhooks, to follow its status.
    pub async fn get(&self, screening_id: &str) -> Result<models::Screening, Error> {
        self.client.send(ApiRequest::new("GET", format!("/screenings/{}", enc(screening_id)))).await?.one()
    }

    /// Create a Screening
    ///
    /// Plays your stored Videos on the server clock with the regular player, so nobody streams. A
    /// premiere plays one Video (`video_id`) at `starts_at`; with no `starts_at` it plays now. A 24/7
    /// channel plays a list (`items`) and `loops`. Each Video must be ready to play and have a length.
    /// The Pro plan keeps one looping Screening scheduled or playing at a time.
    pub async fn create(&self, body: &CreateScreening) -> Result<models::Screening, Error> {
        self.client.send(ApiRequest::new("POST", "/screenings".to_owned()).json(body.to_wire())).await?.one()
    }

    /// Update a Screening
    ///
    /// Changes its start time, list, loop, title or label. A field left out stays as it is. The
    /// start time changes only before the Screening starts. While it plays, only a channel takes a
    /// new list or loop: the Video playing now plays to its end, then the new list goes on with the
    /// Video after it in the new list, or with its first Video when the new list no longer has it.
    /// A title or label change shows at once. Any other change to a playing, ended or cancelled
    /// Screening is a 409.
    pub async fn update(&self, screening_id: &str, body: &UpdateScreening) -> Result<models::Screening, Error> {
        self.client
            .send(ApiRequest::new("PATCH", format!("/screenings/{}", enc(screening_id))).json(body.to_wire()))
            .await?
            .one()
    }
}

/// The `search` calls, from [`Client::search`].
#[derive(Debug, Clone, Copy)]
pub struct Search<'a> {
    pub(crate) client: &'a Client,
}

impl Search<'_> {
    /// Search video moments
    ///
    /// Searches the transcripts of your Videos by meaning and returns the matching moments.
    /// When nothing in the search scope has been indexed yet, it returns a 200 with
    /// `index_status: unavailable` and no moments, not an error.
    pub async fn query(&self, query: &SearchQuery) -> Result<models::Search, Error> {
        self.client.send(ApiRequest::new("GET", "/search".to_owned()).query(query.to_query())).await?.one()
    }
}

/// The `stats` calls, from [`Client::stats`].
#[derive(Debug, Clone, Copy)]
pub struct Stats<'a> {
    pub(crate) client: &'a Client,
}

impl Stats<'_> {
    /// List Daily Rows
    ///
    /// Returns the viewing totals of each of your Videos for each finished UTC day, ordered by
    /// date and then by Video, in cursor pages. Pass `filter\[from\]` and `filter\[to\]` for a range
    /// of days, or `filter\[changed_since\]` for the rows that changed since your last read. Pass
    /// both to get only the rows in the range that changed. Today's row comes back only when Lakeview counted today early by hand. A deleted Video's rows come back with `video_deleted: true`.
    pub fn daily_rows(&self) -> ListStream<models::DailyRow> {
        list::cursor(self.client.clone(), ApiRequest::new("GET", "/daily-rows".to_owned()))
    }

    /// List Daily Rows
    ///
    /// Returns the viewing totals of each of your Videos for each finished UTC day, ordered by
    /// date and then by Video, in cursor pages. Pass `filter\[from\]` and `filter\[to\]` for a range
    /// of days, or `filter\[changed_since\]` for the rows that changed since your last read. Pass
    /// both to get only the rows in the range that changed. Today's row comes back only when Lakeview counted today early by hand. A deleted Video's rows come back with `video_deleted: true`.
    ///
    /// Takes filters.
    pub fn daily_rows_with(&self, query: &StatsDailyRowsQuery) -> ListStream<models::DailyRow> {
        list::cursor(self.client.clone(), ApiRequest::new("GET", "/daily-rows".to_owned()).query(query.to_query()))
    }

    /// List Live Rows
    ///
    /// Returns the live viewing totals of each of your Live Streams for each finished UTC day,
    /// ordered by date and then by Live Stream, in cursor pages. Pass `filter\[from\]` and
    /// `filter\[to\]` for a range of days, or `filter\[changed_since\]` for the rows that changed
    /// since your last read. Pass both to get only the rows in the range that changed. Add
    /// `filter\[live_stream_id\]` for one Live Stream. Today's row comes back only when Lakeview
    /// counted today early by hand. A row names
    /// its recording Video once the live has one; the replay counts on that Video's Daily Rows.
    pub fn live_rows(&self) -> ListStream<models::LiveRow> {
        list::cursor(self.client.clone(), ApiRequest::new("GET", "/live-rows".to_owned()))
    }

    /// List Live Rows
    ///
    /// Returns the live viewing totals of each of your Live Streams for each finished UTC day,
    /// ordered by date and then by Live Stream, in cursor pages. Pass `filter\[from\]` and
    /// `filter\[to\]` for a range of days, or `filter\[changed_since\]` for the rows that changed
    /// since your last read. Pass both to get only the rows in the range that changed. Add
    /// `filter\[live_stream_id\]` for one Live Stream. Today's row comes back only when Lakeview
    /// counted today early by hand. A row names
    /// its recording Video once the live has one; the replay counts on that Video's Daily Rows.
    ///
    /// Takes filters.
    pub fn live_rows_with(&self, query: &StatsLiveRowsQuery) -> ListStream<models::LiveRow> {
        list::cursor(self.client.clone(), ApiRequest::new("GET", "/live-rows".to_owned()).query(query.to_query()))
    }

    /// Get a Video's Totals
    ///
    /// Returns the Video's all-time viewing as three parts: `live` is the viewing of the Live
    /// Stream the Video was recorded from, `on_demand` is the viewing of the Video itself, and
    /// `whole` is both together. Each part has viewers, plays, minutes watched, completion rate
    /// and average percent watched. A viewer with a `viewer_ref` counts once in a part however
    /// many days they came back, and once in `whole` when they watched both live and on demand.
    /// A viewer without a `viewer_ref` counts once per day by the edge's daily hash of their IP
    /// address and User-Agent, made with a key deleted at the end of the day, so one who came back
    /// on another day counts again. A Play without that hash counts as one viewer. The totals are
    /// counted each night for finished UTC days, so today's viewing is not in them yet, unless
    /// Lakeview counted today early by hand. A Video that was not recorded from a live answers in
    /// the same shape, with an empty `live` part. The totals stay after the Video is deleted, and
    /// this call still returns them.
    pub async fn totals(&self, video_id: &str) -> Result<models::VideoTotals, Error> {
        self.client.send(ApiRequest::new("GET", format!("/videos/{}/totals", enc(video_id)))).await?.one()
    }

    /// List a Video's Viewer Rows
    ///
    /// Returns one row for each `viewer_ref` that played the Video, or the Live Stream it was
    /// recorded from, with the seconds that viewer watched live and on demand, ordered by
    /// `viewer_ref`, in cursor pages. A part of the Video or a minute of the live counts once per
    /// viewer, however often and on however many devices it was played. Viewing without a
    /// `viewer_ref` has no row. The rows are counted each night for finished UTC days, so today's
    /// viewing is not in them yet, unless Lakeview counted today early by hand. Pass `filter\[viewer_ref\]` for one viewer, or
    /// `filter\[changed_since\]` for the rows that changed since your last read. For a share
    /// of the Video, divide `on_demand_seconds_watched` by its `duration`. For a share of the live,
    /// divide `live_seconds_watched` by the time the Live Stream was on air. Never add the two.
    /// The rows stay after the Video is deleted, and this call still returns them.
    pub fn viewers(&self, video_id: &str) -> ListStream<models::ViewerRow> {
        list::cursor(self.client.clone(), ApiRequest::new("GET", format!("/videos/{}/viewers", enc(video_id))))
    }

    /// List a Video's Viewer Rows
    ///
    /// Returns one row for each `viewer_ref` that played the Video, or the Live Stream it was
    /// recorded from, with the seconds that viewer watched live and on demand, ordered by
    /// `viewer_ref`, in cursor pages. A part of the Video or a minute of the live counts once per
    /// viewer, however often and on however many devices it was played. Viewing without a
    /// `viewer_ref` has no row. The rows are counted each night for finished UTC days, so today's
    /// viewing is not in them yet, unless Lakeview counted today early by hand. Pass `filter\[viewer_ref\]` for one viewer, or
    /// `filter\[changed_since\]` for the rows that changed since your last read. For a share
    /// of the Video, divide `on_demand_seconds_watched` by its `duration`. For a share of the live,
    /// divide `live_seconds_watched` by the time the Live Stream was on air. Never add the two.
    /// The rows stay after the Video is deleted, and this call still returns them.
    ///
    /// Takes filters.
    pub fn viewers_with(&self, video_id: &str, query: &StatsViewersQuery) -> ListStream<models::ViewerRow> {
        list::cursor(
            self.client.clone(),
            ApiRequest::new("GET", format!("/videos/{}/viewers", enc(video_id))).query(query.to_query()),
        )
    }
}

/// The `team` calls, from [`Client::team`].
#[derive(Debug, Clone, Copy)]
pub struct Team<'a> {
    pub(crate) client: &'a Client,
}

impl Team<'_> {
    /// Get the Team's embed origins
    ///
    /// Returns the Team-wide origins (`https://host\[:port\]`) allowed to embed the Team's
    /// Videos, newest first. A Video with its own origin list uses that list instead.
    pub async fn embed_origins(&self) -> Result<models::TeamEmbedOrigins, Error> {
        self.client.send(ApiRequest::new("GET", "/team/embed-origins".to_owned())).await?.one()
    }

    /// Remove an origin from the Team's Origin Allowlist
    ///
    /// Stops one origin from embedding the Team's Videos. Removing an origin that is not listed
    /// changes nothing and still succeeds, so the call is safe to repeat. Returns the list after
    /// the change.
    pub async fn remove_embed_origin(&self, origin: &str) -> Result<models::TeamEmbedOrigins, Error> {
        self.client
            .send(
                ApiRequest::new("DELETE", "/team/embed-origins".to_owned())
                    .query(vec![("origin".to_owned(), origin.to_string())]),
            )
            .await?
            .one()
    }

    /// Add an origin to the Team's Origin Allowlist
    ///
    /// Allows one more origin (`http` or `https`, `scheme://host\[:port\]`, with no path and no
    /// wildcard) to embed the Team's Videos. Adding an origin that is already listed changes
    /// nothing and still succeeds, so the call is safe to repeat. A Team can list 50 origins; one
    /// more gets a 422. Returns the list after the change.
    pub async fn add_embed_origin(&self, body: &EmbedOrigin) -> Result<models::TeamEmbedOrigins, Error> {
        self.client.send(ApiRequest::new("POST", "/team/embed-origins".to_owned()).json(body.to_wire())).await?.one()
    }

    /// Get the overage budget
    ///
    /// Returns the monthly overage limit you set, the projected overage for this period, how much
    /// is left, and the alert level. Amounts are whole cents.
    pub async fn overage_budget(&self) -> Result<models::TeamOverageBudget, Error> {
        self.client.send(ApiRequest::new("GET", "/team/overage-budget".to_owned())).await?.one()
    }

    /// Set or clear the overage budget
    ///
    /// Sets the monthly overage limit in whole cents. Send null, or
    /// leave the amount out, to remove the limit. Only paid plans can set one; a free plan gets a
    /// 422. The smallest amount is one cent. Returns the updated budget and projected overage.
    pub async fn update_overage_budget_cents(
        &self,
        body: &TeamUpdateOverageBudgetCents,
    ) -> Result<models::TeamOverageBudget, Error> {
        self.client.send(ApiRequest::new("PUT", "/team/overage-budget".to_owned()).json(body.to_wire())).await?.one()
    }

    /// Get storage sync status
    ///
    /// Returns two storage figures and whether they agree: the running total that usage checks
    /// use, and the sum of every recorded storage change, which is the true figure. A daily job
    /// corrects the running total when the two drift apart.
    pub async fn storage(&self) -> Result<models::StorageSyncStatus, Error> {
        self.client.send(ApiRequest::new("GET", "/team/storage".to_owned())).await?.one()
    }

    /// Get the Team's usage
    ///
    /// Returns this period's usage lines for storage, processing and semantic searches, plus
    /// live streaming and Studio hours when the plan includes them. Each line has the amount used, the plan cap
    /// and, for the monthly meters, a projected end-of-period figure. Live streaming is counted
    /// in hundredths of a connected minute, whatever kind of stream it is. The
    /// response also says whether the plan includes live streaming, and gives the overage
    /// budget's state: the budget, the projected overage, the headroom left, and the alert level. On a plan with
    /// webinars it also gives the Live levels: guests on the Studio Stage at once, people in a
    /// webinar's room at once, and this month's webinar emails against the plan's level.
    pub async fn usage(&self) -> Result<models::TeamUsage, Error> {
        self.client.send(ApiRequest::new("GET", "/team/usage".to_owned())).await?.one()
    }
}

/// The `testAccounts` calls, from [`Client::test_accounts`].
#[derive(Debug, Clone, Copy)]
pub struct TestAccounts<'a> {
    pub(crate) client: &'a Client,
}

impl TestAccounts<'_> {
    /// Create a test account
    ///
    /// Makes a test account that lasts 12 hours and answers once with its API token. Send no
    /// token and no body. The account can upload, caption, search and embed on localhost only,
    /// every Video carries a TEST mark, and the account is deleted with everything in it when
    /// it expires, unless a person opens `claim_url` first and keeps it as a Free account.
    pub async fn create(&self) -> Result<models::TestAccount, Error> {
        self.client.send(ApiRequest::new("POST", "/test-accounts".to_owned())).await?.one()
    }
}

/// The `uploads` calls, from [`Client::uploads`].
#[derive(Debug, Clone, Copy)]
pub struct Uploads<'a> {
    pub(crate) client: &'a Client,
}

impl Uploads<'_> {
    /// Cancel an Upload Session
    ///
    /// Stops the multipart upload, discards the parts uploaded so far, and marks the session
    /// `cancelled`.
    pub async fn cancel(&self, upload_session_id: &str) -> Result<models::UploadSession, Error> {
        self.client.send(ApiRequest::new("POST", format!("/uploads/{}/cancel", enc(upload_session_id)))).await?.one()
    }

    /// Check for duplicate content
    ///
    /// Says whether you already have a Video whose file matches the given SHA-256 hash, and
    /// points to that Video when you do. It only warns: no match is a 200 with
    /// `duplicate: false`, and a match never blocks an upload.
    pub async fn check_duplicate(&self, content_hash: &str) -> Result<models::DuplicateContent, Error> {
        self.client
            .send(
                ApiRequest::new("GET", "/uploads/duplicate-check".to_owned())
                    .query(vec![("content_hash".to_owned(), content_hash.to_string())]),
            )
            .await?
            .one()
    }

    /// Finalize an Upload Session
    ///
    /// Completes the upload from the list of part numbers and ETags you send, then creates the
    /// Video and starts processing it. Returns the Video. Poll the Video, or its Operation, to
    /// see how processing ends.
    pub async fn finalize(
        &self,
        upload_session_id: &str,
        body: &FinalizeUploadSession,
    ) -> Result<models::Video, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/uploads/{}/finalize", enc(upload_session_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// Finalize an Upload Session
    ///
    /// Completes the upload from the list of part numbers and ETags you send, then creates the
    /// Video and starts processing it. Returns the Video. Poll the Video, or its Operation, to
    /// see how processing ends.
    ///
    /// Takes filters.
    pub async fn finalize_with(
        &self,
        upload_session_id: &str,
        query: &UploadsFinalizeQuery,
        body: &FinalizeUploadSession,
    ) -> Result<models::Video, Error> {
        self.client
            .send(
                ApiRequest::new("POST", format!("/uploads/{}/finalize", enc(upload_session_id)))
                    .query(query.to_query())
                    .json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// Resume an Upload Session
    ///
    /// Returns the parts already uploaded and fresh presigned URLs for the rest, so an
    /// interrupted upload can carry on. An upload that has expired returns a 404.
    pub async fn resume_session(&self, upload_session_id: &str) -> Result<models::UploadSession, Error> {
        self.client.send(ApiRequest::new("POST", format!("/uploads/{}/resume", enc(upload_session_id)))).await?.one()
    }

    /// Retrieve an Upload Session
    ///
    /// Returns the session's status, the file it is for, and the part size and count. To see
    /// which parts are already uploaded, call resume instead.
    pub async fn get(&self, upload_session_id: &str) -> Result<models::UploadSession, Error> {
        self.client.send(ApiRequest::new("GET", format!("/uploads/{}", enc(upload_session_id)))).await?.one()
    }

    /// Start an Upload Session
    ///
    /// Creates a multipart Upload Session and returns it with presigned URLs for uploading the
    /// parts. Send `dry_run` to check the processing Allowance and storage Quota and get
    /// the cost estimate as a `cost-estimates` resource without creating anything. A refused upload
    /// returns 402 with the same estimate in the error document's `meta.cost`.
    pub async fn create_session(&self, body: &CreateUploadSession) -> Result<models::UploadSession, Error> {
        self.client.send(ApiRequest::new("POST", "/uploads".to_owned()).json(body.to_wire())).await?.one()
    }

    /// What `create_session` would cost, without doing it.
    pub async fn preview_create_session(&self, body: &CreateUploadSession) -> Result<models::CostEstimate, Error> {
        self.client.send(ApiRequest::new("POST", "/uploads".to_owned()).json(body.to_wire()).dry_run()).await?.one()
    }
}

/// The `videos` calls, from [`Client::videos`].
#[derive(Debug, Clone, Copy)]
pub struct Videos<'a> {
    pub(crate) client: &'a Client,
}

impl Videos<'_> {
    /// Delete a tag
    ///
    /// Takes the tag off every Video that has it, deleted Videos included. The Videos are not
    /// changed in any other way: no `video.updated` webhook is sent for them, and their
    /// `updated_at` stays as it is. Find the tag's id in `GET /v1/tags`. Returns no content.
    pub async fn delete_tag(&self, tag_id: &str) -> Result<(), Error> {
        self.client.send(ApiRequest::new("DELETE", format!("/tags/{}", enc(tag_id)))).await.map(|_| ())
    }

    /// List tags
    ///
    /// Returns all of your Team's tags, including unused tags, sorted by name. The list is not
    /// paginated.
    pub async fn tags(&self) -> Result<Vec<models::Tag>, Error> {
        self.client.send(ApiRequest::new("GET", "/tags".to_owned())).await?.many()
    }

    /// Rename a tag
    ///
    /// Every Video that has the tag shows the new name. The name is normalized to lowercase words
    /// joined by hyphens and may be at most 50 characters in that form. A name another tag of
    /// your Team already has returns 422: the two tags are not merged. No `video.updated` webhook
    /// is sent for the Videos that have the tag, and their `updated_at` stays as it is.
    pub async fn rename_tag(&self, tag_id: &str, body: &RenameTag) -> Result<models::Tag, Error> {
        self.client.send(ApiRequest::new("PATCH", format!("/tags/{}", enc(tag_id))).json(body.to_wire())).await?.one()
    }

    /// Archive a Video
    ///
    /// Deletes the Video's renditions and storyboard and keeps the Source, poster and thumbnail.
    /// The Video can't be played until you reprocess it. Only a Ready Video that didn't come from
    /// a live stream can be archived. While a job runs on the Video, such as a retry, a re-encode or
    /// new thumbnails, the answer is 422 even though the Video reads `ready`: archive it once that
    /// job has finished. Archiving costs nothing. Returns the updated Video.
    pub async fn archive(&self, video_id: &str) -> Result<models::Video, Error> {
        self.client.send(ApiRequest::new("POST", format!("/videos/{}/archive", enc(video_id)))).await?.one()
    }

    /// Archive a Video
    ///
    /// Deletes the Video's renditions and storyboard and keeps the Source, poster and thumbnail.
    /// The Video can't be played until you reprocess it. Only a Ready Video that didn't come from
    /// a live stream can be archived. While a job runs on the Video, such as a retry, a re-encode or
    /// new thumbnails, the answer is 422 even though the Video reads `ready`: archive it once that
    /// job has finished. Archiving costs nothing. Returns the updated Video.
    ///
    /// Takes filters.
    pub async fn archive_with(&self, video_id: &str, query: &VideosArchiveQuery) -> Result<models::Video, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/videos/{}/archive", enc(video_id))).query(query.to_query()))
            .await?
            .one()
    }

    /// Request a caption translation
    ///
    /// Starts one translation per requested language from the captions of one of the Video's
    /// audio tracks: the primary track unless you send `audio_track_id`. It returns what
    /// happened to each language. Each new caption track appears in
    /// the Video's assets when its translation finishes. A language that matches the source,
    /// or that already has a caption when `retranslate` is false, comes back as skipped and
    /// costs nothing. A plan without caption translation gets a 402.
    pub async fn request_caption_translations(
        &self,
        video_id: &str,
        body: &RequestCaptionTranslation,
    ) -> Result<Vec<models::CaptionTranslation>, Error> {
        self.client
            .send(
                ApiRequest::new("POST", format!("/videos/{}/caption-translations", enc(video_id))).json(body.to_wire()),
            )
            .await?
            .many()
    }

    /// What `request_caption_translations` would cost, without doing it.
    pub async fn preview_request_caption_translations(
        &self,
        video_id: &str,
        body: &RequestCaptionTranslation,
    ) -> Result<models::CostEstimate, Error> {
        self.client
            .send(
                ApiRequest::new("POST", format!("/videos/{}/caption-translations", enc(video_id)))
                    .json(body.to_wire())
                    .dry_run(),
            )
            .await?
            .one()
    }

    /// Replace a Video's chapters
    ///
    /// Stores the list you send as the Video's chapters, in place of the ones it has, and
    /// rebuilds the chapters WebVTT track from it. Send every chapter, in time order: the first
    /// starts at 0, and each one ends where the next starts. An empty list removes the chapters.
    /// A later processing run never replaces chapters saved here; after an empty list the Video
    /// has none saved, so a later run may add generated ones. The Video needs a known duration,
    /// so it must have finished processing. Returns the stored chapters.
    pub async fn replace_chapters(&self, video_id: &str, body: &EditChapters) -> Result<models::Chapters, Error> {
        self.client
            .send(ApiRequest::new("PUT", format!("/videos/{}/chapters", enc(video_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// Delete a Video
    ///
    /// The Video leaves the library at once, stops playing within about a minute, stops counting as
    /// storage, and any processing still running stops. It can't be brought back. Lakeview deletes
    /// its files, including the Source, 7 days later, unless it must keep them as evidence. Returns
    /// no content.
    pub async fn delete(&self, video_id: &str) -> Result<(), Error> {
        self.client.send(ApiRequest::new("DELETE", format!("/videos/{}", enc(video_id)))).await.map(|_| ())
    }

    /// Move a Video to a Folder
    ///
    /// Files the Video in one of your Folders, or takes it back to the top level when
    /// `folder_id` is null. A Video is in at most one Folder. Returns the updated Video.
    pub async fn move_to_folder(&self, video_id: &str, body: &MoveVideoToFolder) -> Result<models::Video, Error> {
        self.client
            .send(ApiRequest::new("PUT", format!("/videos/{}/folder", enc(video_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// Move a Video to a Folder
    ///
    /// Files the Video in one of your Folders, or takes it back to the top level when
    /// `folder_id` is null. A Video is in at most one Folder. Returns the updated Video.
    ///
    /// Takes filters.
    pub async fn move_to_folder_with(
        &self,
        video_id: &str,
        query: &VideosMoveToFolderQuery,
        body: &MoveVideoToFolder,
    ) -> Result<models::Video, Error> {
        self.client
            .send(
                ApiRequest::new("PUT", format!("/videos/{}/folder", enc(video_id)))
                    .query(query.to_query())
                    .json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// List Videos
    ///
    /// Returns a paginated list of all your Videos, newest first. Pass `filter\[folder_id\]` with a
    /// Folder id to list only the Videos directly in it, add `filter\[include_subfolders\]=true` to
    /// also list the Videos in every Folder inside it, or pass `filter\[folder_id\]=null` for the
    /// Videos not in any Folder. Pass `filter\[tags\]=a,b` to list only the Videos that have every
    /// one of those tags. Pass `filter\[custom_fields.\<key>\]=\<value>` to list only the Videos whose
    /// custom field holds that value, `filter\[custom_fields_missing\]=a,b` for the Videos with no
    /// value for those fields, and `filter\[not_matching_fields\]=true` for the Videos with fields that
    /// do not match their field schema. Pass `filter\[search\]` to list only the Videos whose title
    /// contains the text, `filter\[status\]=ready` for the Videos that can play now, and
    /// `filter\[origin\]` for the Videos that were `uploaded`, `imported` or recorded `live`, or a
    /// comma-separated mix such as `uploaded,imported`. The filters can be used together.
    /// `meta.total` counts every Video the filters list; add `filter\[status\]=ready` and it counts
    /// how many of them can play now.
    pub fn list(&self) -> ListStream<models::Video> {
        list::pages(self.client.clone(), ApiRequest::new("GET", "/videos".to_owned()))
    }

    /// List Videos
    ///
    /// Returns a paginated list of all your Videos, newest first. Pass `filter\[folder_id\]` with a
    /// Folder id to list only the Videos directly in it, add `filter\[include_subfolders\]=true` to
    /// also list the Videos in every Folder inside it, or pass `filter\[folder_id\]=null` for the
    /// Videos not in any Folder. Pass `filter\[tags\]=a,b` to list only the Videos that have every
    /// one of those tags. Pass `filter\[custom_fields.\<key>\]=\<value>` to list only the Videos whose
    /// custom field holds that value, `filter\[custom_fields_missing\]=a,b` for the Videos with no
    /// value for those fields, and `filter\[not_matching_fields\]=true` for the Videos with fields that
    /// do not match their field schema. Pass `filter\[search\]` to list only the Videos whose title
    /// contains the text, `filter\[status\]=ready` for the Videos that can play now, and
    /// `filter\[origin\]` for the Videos that were `uploaded`, `imported` or recorded `live`, or a
    /// comma-separated mix such as `uploaded,imported`. The filters can be used together.
    /// `meta.total` counts every Video the filters list; add `filter\[status\]=ready` and it counts
    /// how many of them can play now.
    ///
    /// Takes filters.
    pub fn list_with(&self, query: &VideosListQuery) -> ListStream<models::Video> {
        list::pages(self.client.clone(), ApiRequest::new("GET", "/videos".to_owned()).query(query.to_query()))
    }

    /// Fetch playback credentials for a Video
    ///
    /// Creates a Playback Token and returns the playlist URL and the other media URLs
    /// that carry it, as a JSON:API resource. The token expires after 20 minutes by default; call this
    /// endpoint again for a fresh one.
    pub async fn playback(&self, video_id: &str) -> Result<models::Playback, Error> {
        self.client.send(ApiRequest::new("GET", format!("/videos/{}/playback", enc(video_id)))).await?.one()
    }

    /// Fetch playback credentials for a Video
    ///
    /// Creates a Playback Token and returns the playlist URL and the other media URLs
    /// that carry it, as a JSON:API resource. The token expires after 20 minutes by default; call this
    /// endpoint again for a fresh one.
    ///
    /// Takes filters.
    pub async fn playback_with(&self, video_id: &str, query: &VideosPlaybackQuery) -> Result<models::Playback, Error> {
        self.client
            .send(ApiRequest::new("GET", format!("/videos/{}/playback", enc(video_id))).query(query.to_query()))
            .await?
            .one()
    }

    /// Turn off a Video's public link
    ///
    /// The public link stops working at once. People already watching are cut off within about a
    /// minute. The Video's watch links keep working. Turning it on again creates a new
    /// link. Calling this twice is harmless. Returns no content.
    pub async fn turn_off_public_link(&self, video_id: &str) -> Result<(), Error> {
        self.client.send(ApiRequest::new("DELETE", format!("/videos/{}/public-link", enc(video_id)))).await.map(|_| ())
    }

    /// Get a Video's public link
    ///
    /// Returns the Video's public link with its `url`. Unlike a watch link, a public link can be
    /// read again at any time. Returns 404 while the Video has no public link, and for the replay
    /// of an event that is embed only.
    pub async fn public_link(&self, video_id: &str) -> Result<models::PublicLink, Error> {
        self.client.send(ApiRequest::new("GET", format!("/videos/{}/public-link", enc(video_id)))).await?.one()
    }

    /// Turn on a Video's public link
    ///
    /// Gives the Video one public link that never expires and shows no viewer watermark. Anyone
    /// who has the link can watch without signing in. Calling this again returns the same link.
    /// On the Free plan it is refused with 422, because links there last 24 hours at most. The
    /// replay of an event that is embed only takes no links and answers 403 `forbidden`.
    pub async fn turn_on_public_link(&self, video_id: &str) -> Result<models::PublicLink, Error> {
        self.client.send(ApiRequest::new("PUT", format!("/videos/{}/public-link", enc(video_id)))).await?.one()
    }

    /// List a Video's renditions
    ///
    /// Returns the Video's HLS renditions, one per quality level, as a JSON:API collection. A
    /// Video read can include the same renditions. This endpoint returns them on their own,
    /// without the Video.
    pub async fn renditions(&self, video_id: &str) -> Result<Vec<models::Rendition>, Error> {
        self.client.send(ApiRequest::new("GET", format!("/videos/{}/renditions", enc(video_id)))).await?.many()
    }

    /// Replace a Video's Source
    ///
    /// Uses the file from an Upload Session, with every part uploaded but not finalized, as the
    /// Video's new Source and reprocesses the Video. Corrections to the Transcript are dropped with
    /// the old file. Returns an Operation for the new job. A retry with the same Idempotency-Key
    /// returns the same Operation and doesn't process the file twice. The Operation's
    /// `preserved_caption_count` says how many captions were kept: one per language, and a caption
    /// a person uploaded or corrected before a machine translation. When two captions a person
    /// uploaded or corrected share a language, the replace is refused with a 422 that names the
    /// language, and nothing changes: delete the ones you don't need and send it again. Until the
    /// new Source is ready, uploading, correcting or deleting a caption can return 409. A 409
    /// that says Lakeview is about to finish an update of the Video keeps the file in the Upload
    /// Session: send the same request again after the `Retry-After` wait, and with the same
    /// Idempotency-Key it runs again. When
    /// storage is refused, you get `storage_quota_exceeded` or `overage_limit_reached` (402) with the cost
    /// estimate in the error document's `meta.cost`.
    pub async fn replace_source(&self, video_id: &str, body: &ReplaceVideoSource) -> Result<models::Operation, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/videos/{}/replace-source", enc(video_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// Replace a Video's Source
    ///
    /// Uses the file from an Upload Session, with every part uploaded but not finalized, as the
    /// Video's new Source and reprocesses the Video. Corrections to the Transcript are dropped with
    /// the old file. Returns an Operation for the new job. A retry with the same Idempotency-Key
    /// returns the same Operation and doesn't process the file twice. The Operation's
    /// `preserved_caption_count` says how many captions were kept: one per language, and a caption
    /// a person uploaded or corrected before a machine translation. When two captions a person
    /// uploaded or corrected share a language, the replace is refused with a 422 that names the
    /// language, and nothing changes: delete the ones you don't need and send it again. Until the
    /// new Source is ready, uploading, correcting or deleting a caption can return 409. A 409
    /// that says Lakeview is about to finish an update of the Video keeps the file in the Upload
    /// Session: send the same request again after the `Retry-After` wait, and with the same
    /// Idempotency-Key it runs again. When
    /// storage is refused, you get `storage_quota_exceeded` or `overage_limit_reached` (402) with the cost
    /// estimate in the error document's `meta.cost`.
    ///
    /// Takes filters.
    pub async fn replace_source_with(
        &self,
        video_id: &str,
        query: &VideosReplaceSourceQuery,
        body: &ReplaceVideoSource,
    ) -> Result<models::Operation, Error> {
        self.client
            .send(
                ApiRequest::new("POST", format!("/videos/{}/replace-source", enc(video_id)))
                    .query(query.to_query())
                    .json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// Reprocess a Video
    ///
    /// Deletes the generated files and builds them all again from the Video's Source. A
    /// Transcript you corrected is kept, and its captions are made again from it. Returns an
    /// Operation for the new job. This call costs money, so it supports a dry run that returns
    /// the cost estimate as a `cost-estimates` resource without starting anything. A call your quota
    /// or budget refuses returns the same estimate in the error document's `meta.cost`.
    pub async fn reprocess(&self, video_id: &str) -> Result<models::Operation, Error> {
        self.client.send(ApiRequest::new("POST", format!("/videos/{}/reprocess", enc(video_id)))).await?.one()
    }

    /// Reprocess a Video
    ///
    /// Deletes the generated files and builds them all again from the Video's Source. A
    /// Transcript you corrected is kept, and its captions are made again from it. Returns an
    /// Operation for the new job. This call costs money, so it supports a dry run that returns
    /// the cost estimate as a `cost-estimates` resource without starting anything. A call your quota
    /// or budget refuses returns the same estimate in the error document's `meta.cost`.
    ///
    /// Takes filters.
    pub async fn reprocess_with(
        &self,
        video_id: &str,
        query: &VideosReprocessQuery,
    ) -> Result<models::Operation, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/videos/{}/reprocess", enc(video_id))).query(query.to_query()))
            .await?
            .one()
    }

    /// What `reprocess` would cost, without doing it.
    pub async fn preview_reprocess(&self, video_id: &str) -> Result<models::CostEstimate, Error> {
        self.client.send(ApiRequest::new("POST", format!("/videos/{}/reprocess", enc(video_id))).dry_run()).await?.one()
    }

    /// Transcribe a Video again
    ///
    /// Runs transcription again on the primary audio track, from its audio. The new transcript
    /// replaces the old one, even one a person corrected, and the captions made from it are made
    /// again. Translations made from the old transcript are kept, with
    /// `made_from_replaced_transcript` set, until you translate them again. Captions a person
    /// uploaded stay. You get a 422 while processing or a transcription is still running. It
    /// records transcription cost like a first run. Returns the Video.
    pub async fn retranscribe(&self, video_id: &str, body: &Retranscribe) -> Result<models::Video, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/videos/{}/retranscribe", enc(video_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// Transcribe a Video again
    ///
    /// Runs transcription again on the primary audio track, from its audio. The new transcript
    /// replaces the old one, even one a person corrected, and the captions made from it are made
    /// again. Translations made from the old transcript are kept, with
    /// `made_from_replaced_transcript` set, until you translate them again. Captions a person
    /// uploaded stay. You get a 422 while processing or a transcription is still running. It
    /// records transcription cost like a first run. Returns the Video.
    ///
    /// Takes filters.
    pub async fn retranscribe_with(
        &self,
        video_id: &str,
        query: &VideosRetranscribeQuery,
        body: &Retranscribe,
    ) -> Result<models::Video, Error> {
        self.client
            .send(
                ApiRequest::new("POST", format!("/videos/{}/retranscribe", enc(video_id)))
                    .query(query.to_query())
                    .json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// What `retranscribe` would cost, without doing it.
    pub async fn preview_retranscribe(
        &self,
        video_id: &str,
        body: &Retranscribe,
    ) -> Result<models::CostEstimate, Error> {
        self.client
            .send(
                ApiRequest::new("POST", format!("/videos/{}/retranscribe", enc(video_id)))
                    .json(body.to_wire())
                    .dry_run(),
            )
            .await?
            .one()
    }

    /// Retry a Video's failed stages
    ///
    /// Runs again only the steps of the most recent job that didn't finish. Returns an Operation
    /// for those steps. It supports a dry run and returns the cost estimate the same way as
    /// reprocess.
    pub async fn retry_failed(&self, video_id: &str) -> Result<models::Operation, Error> {
        self.client.send(ApiRequest::new("POST", format!("/videos/{}/retry-failed", enc(video_id)))).await?.one()
    }

    /// Retry a Video's failed stages
    ///
    /// Runs again only the steps of the most recent job that didn't finish. Returns an Operation
    /// for those steps. It supports a dry run and returns the cost estimate the same way as
    /// reprocess.
    ///
    /// Takes filters.
    pub async fn retry_failed_with(
        &self,
        video_id: &str,
        query: &VideosRetryFailedQuery,
    ) -> Result<models::Operation, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/videos/{}/retry-failed", enc(video_id))).query(query.to_query()))
            .await?
            .one()
    }

    /// What `retry_failed` would cost, without doing it.
    pub async fn preview_retry_failed(&self, video_id: &str) -> Result<models::CostEstimate, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/videos/{}/retry-failed", enc(video_id))).dry_run())
            .await?
            .one()
    }

    /// Retrieve a Video
    ///
    /// Returns the Video, including its most recent processing job.
    pub async fn get(&self, video_id: &str) -> Result<models::Video, Error> {
        self.client.send(ApiRequest::new("GET", format!("/videos/{}", enc(video_id)))).await?.one()
    }

    /// Retrieve a Video
    ///
    /// Returns the Video, including its most recent processing job.
    ///
    /// Takes filters.
    pub async fn get_with(&self, video_id: &str, query: &VideosGetQuery) -> Result<models::Video, Error> {
        self.client
            .send(ApiRequest::new("GET", format!("/videos/{}", enc(video_id))).query(query.to_query()))
            .await?
            .one()
    }

    /// Create a Video
    ///
    /// Creates a Video from the metadata you send and returns it.
    pub async fn create(&self, body: &CreateVideo) -> Result<models::Video, Error> {
        self.client.send(ApiRequest::new("POST", "/videos".to_owned()).json(body.to_wire())).await?.one()
    }

    /// Create a Video
    ///
    /// Creates a Video from the metadata you send and returns it.
    ///
    /// Takes filters.
    pub async fn create_with(&self, query: &VideosCreateQuery, body: &CreateVideo) -> Result<models::Video, Error> {
        self.client
            .send(ApiRequest::new("POST", "/videos".to_owned()).query(query.to_query()).json(body.to_wire()))
            .await?
            .one()
    }

    /// Transcribe a Video anyway
    ///
    /// Lakeview does not transcribe a track it heard no speech in, so the Video gets no captions.
    /// Speech that is very quiet, or limited hard under music, can be missed. This sends the
    /// primary audio track for transcription anyway. It is offered only when that check skipped
    /// the track, or when an earlier forced run was refused by spending limits or failed; otherwise
    /// you get a 422. It records transcription cost. The transcript and captions appear in the
    /// Video's assets when the run finishes. Returns the Video.
    pub async fn transcribe_anyway(&self, video_id: &str) -> Result<models::Video, Error> {
        self.client.send(ApiRequest::new("POST", format!("/videos/{}/transcribe-anyway", enc(video_id)))).await?.one()
    }

    /// Transcribe a Video anyway
    ///
    /// Lakeview does not transcribe a track it heard no speech in, so the Video gets no captions.
    /// Speech that is very quiet, or limited hard under music, can be missed. This sends the
    /// primary audio track for transcription anyway. It is offered only when that check skipped
    /// the track, or when an earlier forced run was refused by spending limits or failed; otherwise
    /// you get a 422. It records transcription cost. The transcript and captions appear in the
    /// Video's assets when the run finishes. Returns the Video.
    ///
    /// Takes filters.
    pub async fn transcribe_anyway_with(
        &self,
        video_id: &str,
        query: &VideosTranscribeAnywayQuery,
    ) -> Result<models::Video, Error> {
        self.client
            .send(
                ApiRequest::new("POST", format!("/videos/{}/transcribe-anyway", enc(video_id))).query(query.to_query()),
            )
            .await?
            .one()
    }

    /// What `transcribe_anyway` would cost, without doing it.
    pub async fn preview_transcribe_anyway(&self, video_id: &str) -> Result<models::CostEstimate, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/videos/{}/transcribe-anyway", enc(video_id))).dry_run())
            .await?
            .one()
    }

    /// Export a Video's Transcript
    ///
    /// Writes the Transcript out as one file and returns it as text in `content`, with a
    /// `filename` to save it under. `txt` has one line for each segment, with the speaker's
    /// name first when the Transcript has speakers. `srt` and `vtt` hold the same cues as the
    /// Video's auto captions. `json` is the stored Transcript, with every word's timing. A
    /// Video that has no Transcript yet answers 404.
    pub async fn export_transcript(
        &self,
        video_id: &str,
        format: &TranscriptFormat,
    ) -> Result<models::TranscriptExport, Error> {
        self.client
            .send(
                ApiRequest::new("GET", format!("/videos/{}/transcript/export", enc(video_id)))
                    .query(vec![("format".to_owned(), format.to_string())]),
            )
            .await?
            .one()
    }

    /// Fetch a Video's Transcript
    ///
    /// Returns what was said in the Video, segment by segment, with times in seconds. It is the
    /// Transcript of the Video's primary audio track, the one its auto captions are made from.
    /// A Video that has no Transcript yet answers 404. The word timings are not in this
    /// answer: export the Transcript as `json` to get them.
    pub async fn transcript(&self, video_id: &str) -> Result<models::Transcript, Error> {
        self.client.send(ApiRequest::new("GET", format!("/videos/{}/transcript", enc(video_id)))).await?.one()
    }

    /// Correct a Video's Transcript
    ///
    /// Replaces the text of the segments you send and leaves every other segment, and all the
    /// times, as they are. The auto captions of that language and the search index are made
    /// again from the corrected Transcript, with no new transcription and at no cost. Captions
    /// that a person uploaded, corrected or removed stay as they are (`rebuilds_captions` is false then),
    /// and translated captions are not translated again. A corrected Transcript is
    /// kept when the Video is transcribed again or reprocessed, and its captions are then made
    /// again from it. Replacing the Video's source makes a new Transcript without the
    /// corrections.
    pub async fn correct_transcript(&self, video_id: &str, body: &EditTranscript) -> Result<models::Transcript, Error> {
        self.client
            .send(ApiRequest::new("PUT", format!("/videos/{}/transcript", enc(video_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// Update a Video's metadata
    ///
    /// Replaces the metadata in full. The `tags` you send replace all the current tags, so
    /// `tags` is required on every request. Send an empty array to remove every tag.
    pub async fn update(&self, video_id: &str, body: &VideoMetadata) -> Result<models::Video, Error> {
        self.client.send(ApiRequest::new("PUT", format!("/videos/{}", enc(video_id))).json(body.to_wire())).await?.one()
    }

    /// Update a Video's metadata
    ///
    /// Replaces the metadata in full. The `tags` you send replace all the current tags, so
    /// `tags` is required on every request. Send an empty array to remove every tag.
    ///
    /// Takes filters.
    pub async fn update_with(
        &self,
        video_id: &str,
        query: &VideosUpdateQuery,
        body: &VideoMetadata,
    ) -> Result<models::Video, Error> {
        self.client
            .send(
                ApiRequest::new("PUT", format!("/videos/{}", enc(video_id)))
                    .query(query.to_query())
                    .json(body.to_wire()),
            )
            .await?
            .one()
    }

    /// List a Video's watch links
    ///
    /// Returns the Video's watch links that are still active, newest first. Revoked and expired
    /// links are left out. A listed link has no `url`: it is shown only once, when created. The
    /// list is empty for the replay of an event that is embed only.
    pub async fn watch_links(&self, video_id: &str) -> Result<Vec<models::WatchLink>, Error> {
        self.client.send(ApiRequest::new("GET", format!("/videos/{}/watch-links", enc(video_id)))).await?.many()
    }

    /// Create a watch link
    ///
    /// Creates a link that lets anyone who has it watch this Video without signing in. `expiry`
    /// is one of `1h`, `24h`, `7d`, `30d` or `none`. The response is the only time the link's
    /// `url` is shown, because the server keeps only a hash of it. The replay of an event that is
    /// embed only takes no links and answers 403 `forbidden`.
    pub async fn create_watch_link(
        &self,
        video_id: &str,
        body: &CreateWatchLink,
    ) -> Result<models::CreatedWatchLink, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/videos/{}/watch-links", enc(video_id))).json(body.to_wire()))
            .await?
            .one()
    }

    /// Revoke a watch link
    ///
    /// The link stops working at once. People already watching are cut off when their current
    /// playlist expires. Revoking a link twice is harmless. A Screening's HLS link is revoked
    /// here too. A Folder share link id returns 403;
    /// revoke it through `DELETE /folder-share-links/{shareLink}`. Returns no content.
    pub async fn revoke_watch_link(&self, watch_link_id: &str) -> Result<(), Error> {
        self.client.send(ApiRequest::new("DELETE", format!("/watch-links/{}", enc(watch_link_id)))).await.map(|_| ())
    }

    /// Change a watch link
    ///
    /// Turns `allows_download` on or off for a link that was already sent. The link's address stays
    /// the same and is not in the answer. After it is turned off, a download address that someone
    /// already got works for up to 24 hours. Turning it on needs a paid plan, and a link with a
    /// `viewer_watermark` answers 422. A revoked or expired link answers 409. A Folder share link, a
    /// Public Link and an HLS link answer 403.
    pub async fn update_watch_link(
        &self,
        watch_link_id: &str,
        body: &AllowsDownload,
    ) -> Result<models::WatchLink, Error> {
        self.client
            .send(ApiRequest::new("PATCH", format!("/watch-links/{}", enc(watch_link_id))).json(body.to_wire()))
            .await?
            .one()
    }
}

/// The `viewers` calls, from [`Client::viewers`].
#[derive(Debug, Clone, Copy)]
pub struct Viewers<'a> {
    pub(crate) client: &'a Client,
}

impl Viewers<'_> {
    /// Delete a viewer
    ///
    /// Removes one person from the record of who watched, for example when they ask you to erase
    /// their data: their Viewer Row on every Video of your Team, deleted Videos included, and
    /// their minutes of every live. Plays and minutes watched stay in the totals, without the
    /// person. This cannot be undone. A viewer nobody recorded answers the same way, so the call
    /// is safe to repeat. If the person watches again with the same `viewer_ref`, a new row
    /// starts. Returns no content.
    pub async fn delete(&self, viewer_ref_id: &str) -> Result<(), Error> {
        self.client.send(ApiRequest::new("DELETE", format!("/viewers/{}", enc(viewer_ref_id)))).await.map(|_| ())
    }
}

/// The `webhookEndpoints` calls, from [`Client::webhook_endpoints`].
#[derive(Debug, Clone, Copy)]
pub struct WebhookEndpoints<'a> {
    pub(crate) client: &'a Client,
}

impl WebhookEndpoints<'_> {
    /// List webhook dead letters
    ///
    /// Returns a paginated list of the webhook deliveries that failed every retry, for all your
    /// endpoints, most recent first. With no endpoints, the page is empty.
    pub fn dead_letters(&self) -> ListStream<models::WebhookDeadLetter> {
        list::pages(self.client.clone(), ApiRequest::new("GET", "/team/webhook/dead-letters".to_owned()))
    }

    /// Replay a webhook dead letter
    ///
    /// Sends the dead letter's original payload to its endpoint again as a new delivery, with a
    /// new event id and its own retries. A dead letter you don't own returns 404. When its
    /// endpoint is disabled, you get a 422, because a disabled endpoint receives nothing.
    pub async fn replay_dead_letter(&self, dead_letter_id: &str) -> Result<models::WebhookDeadLetter, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/team/webhook/dead-letters/{}/replay", enc(dead_letter_id))))
            .await?
            .one()
    }

    /// List webhook delivery attempts
    ///
    /// Returns a paginated list of every delivery attempt to any of your webhook endpoints, most
    /// recent first, both successful and failed. With no endpoints, the page is empty.
    pub fn delivery_attempts(&self) -> ListStream<models::WebhookDeliveryAttempt> {
        list::pages(self.client.clone(), ApiRequest::new("GET", "/team/webhook/delivery-attempts".to_owned()))
    }

    /// Delete a webhook endpoint
    ///
    /// Deletes the endpoint. Its delivery attempts and dead letters are deleted with it.
    pub async fn delete(&self, webhook_endpoint_id: &str) -> Result<(), Error> {
        self.client
            .send(ApiRequest::new("DELETE", format!("/webhook-endpoints/{}", enc(webhook_endpoint_id))))
            .await
            .map(|_| ())
    }

    /// List webhook endpoints
    ///
    /// Returns all your webhook endpoints, newest first. The signing secret is never included.
    pub async fn list(&self) -> Result<Vec<models::WebhookEndpoint>, Error> {
        self.client.send(ApiRequest::new("GET", "/webhook-endpoints".to_owned())).await?.many()
    }

    /// Rotate the signing secret
    ///
    /// Replaces the endpoint's signing secret with a new one and returns it this once.
    /// Signatures made with the old secret stop verifying straight away. Other endpoints keep
    /// their secrets.
    pub async fn rotate_secret(&self, webhook_endpoint_id: &str) -> Result<models::WebhookEndpoint, Error> {
        self.client
            .send(ApiRequest::new("POST", format!("/webhook-endpoints/{}/secret", enc(webhook_endpoint_id))))
            .await?
            .one()
    }

    /// Get a webhook endpoint
    ///
    /// Returns one endpoint's URL, subscriptions, status and timestamps. The signing secret is
    /// never returned. An endpoint you don't own returns 404.
    pub async fn get(&self, webhook_endpoint_id: &str) -> Result<models::WebhookEndpoint, Error> {
        self.client
            .send(ApiRequest::new("GET", format!("/webhook-endpoints/{}", enc(webhook_endpoint_id))))
            .await?
            .one()
    }

    /// Create a webhook endpoint
    ///
    /// Adds an endpoint with a delivery URL, the events it subscribes to, and a status. It
    /// creates the endpoint's signing secret and returns it this once. An endpoint created here
    /// always has `is_default` false.
    pub async fn create(&self, body: &WebhookEndpointInput) -> Result<models::WebhookEndpoint, Error> {
        self.client.send(ApiRequest::new("POST", "/webhook-endpoints".to_owned()).json(body.to_wire())).await?.one()
    }

    /// Update a webhook endpoint
    ///
    /// Replaces the endpoint's delivery URL, subscriptions and status. The signing secret and
    /// `is_default` stay the same. To change the secret, rotate it.
    pub async fn update(
        &self,
        webhook_endpoint_id: &str,
        body: &WebhookEndpointInput,
    ) -> Result<models::WebhookEndpoint, Error> {
        self.client
            .send(
                ApiRequest::new("PUT", format!("/webhook-endpoints/{}", enc(webhook_endpoint_id))).json(body.to_wire()),
            )
            .await?
            .one()
    }
}

/// Every operation of the spec: its id, HTTP method, path, and the `resource.method` that sends it.
#[cfg(test)]
pub(crate) const OPERATIONS: &[(&str, &str, &str, &str)] = &[
    ("v1.team.tokens.destroy", "DELETE", "/team/tokens/{tokenId}", "apiTokens.revoke"),
    ("v1.team.tokens.index", "GET", "/team/tokens", "apiTokens.list"),
    ("v1.assets.destroy", "DELETE", "/assets/{asset}", "assets.delete"),
    ("v1.assets.show", "GET", "/assets/{asset}", "assets.get"),
    ("v1.assets.update", "PUT", "/assets/{asset}", "assets.update"),
    ("v1.videos.assets.index", "GET", "/videos/{video}/assets", "assets.forVideo"),
    ("v1.videos.assets.store", "POST", "/videos/{video}/assets", "assets.attach"),
    ("v1.audio-tracks.update", "PATCH", "/audio-tracks/{audioTrack}", "audioTracks.update"),
    (
        "v1.videos.audio-track-uploads.finalize",
        "POST",
        "/videos/{video}/audio-track-uploads/{uploadSession}/finalize",
        "audioTracks.finalizeUpload",
    ),
    ("v1.videos.audio-track-uploads.store", "POST", "/videos/{video}/audio-track-uploads", "audioTracks.createUpload"),
    ("v1.capabilities.index", "GET", "/capabilities", "capabilities.list"),
    ("v1.exports.show", "GET", "/exports/{export}", "exports.get"),
    ("v1.exports.store", "POST", "/exports", "exports.create"),
    ("v1.videos.export", "GET", "/videos/{video}/export", "exports.manifestForVideo"),
    ("v1.field-schemas.index", "GET", "/field-schemas", "fieldSchemas.list"),
    ("v1.folder-share-links.destroy", "DELETE", "/folder-share-links/{shareLink}", "folders.revokeShareLink"),
    ("v1.folder-share-links.update", "PATCH", "/folder-share-links/{shareLink}", "folders.updateShareLink"),
    ("v1.folders.destroy", "DELETE", "/folders/{folder}", "folders.delete"),
    ("v1.folders.index", "GET", "/folders", "folders.list"),
    ("v1.folders.parent.update", "PATCH", "/folders/{folder}/parent", "folders.move"),
    ("v1.folders.share-links.index", "GET", "/folders/{folder}/share-links", "folders.shareLinks"),
    ("v1.folders.share-links.store", "POST", "/folders/{folder}/share-links", "folders.createShareLink"),
    ("v1.folders.show", "GET", "/folders/{folder}", "folders.get"),
    ("v1.folders.store", "POST", "/folders", "folders.create"),
    ("v1.folders.update", "PATCH", "/folders/{folder}", "folders.update"),
    ("v1.imports.retry", "POST", "/imports/{import}/retry", "imports.retry"),
    ("v1.imports.show", "GET", "/imports/{import}", "imports.get"),
    ("v1.imports.store", "POST", "/imports", "imports.createFromUrl"),
    ("v1.live-events.cancel", "POST", "/live-events/{liveEvent}/cancel", "liveEvents.cancel"),
    ("v1.live-events.files.destroy", "DELETE", "/live-events/{liveEvent}/files/{eventFile}", "liveEvents.deleteFile"),
    ("v1.live-events.files.index", "GET", "/live-events/{liveEvent}/files", "liveEvents.files"),
    ("v1.live-events.files.share", "POST", "/live-events/{liveEvent}/files/{eventFile}/share", "liveEvents.shareFile"),
    ("v1.live-events.files.store", "POST", "/live-events/{liveEvent}/files", "liveEvents.addFile"),
    ("v1.live-events.files.update", "PUT", "/live-events/{liveEvent}/files/{eventFile}", "liveEvents.replaceFile"),
    ("v1.live-events.index", "GET", "/live-events", "liveEvents.list"),
    (
        "v1.live-events.registrations.destroy",
        "DELETE",
        "/live-events/{liveEvent}/registrations/{registration}",
        "liveEvents.deleteRegistration",
    ),
    ("v1.live-events.registrations.index", "GET", "/live-events/{liveEvent}/registrations", "liveEvents.registrations"),
    (
        "v1.live-events.registrations.link",
        "POST",
        "/live-events/{liveEvent}/registrations/{registration}/link",
        "liveEvents.sendRegistrationLink",
    ),
    (
        "v1.live-events.registrations.show",
        "GET",
        "/live-events/{liveEvent}/registrations/{registration}",
        "liveEvents.getRegistration",
    ),
    (
        "v1.live-events.registrations.store",
        "POST",
        "/live-events/{liveEvent}/registrations",
        "liveEvents.createRegistration",
    ),
    ("v1.live-events.reschedule", "POST", "/live-events/{liveEvent}/reschedule", "liveEvents.reschedule"),
    ("v1.live-events.show", "GET", "/live-events/{liveEvent}", "liveEvents.get"),
    ("v1.live-events.store", "POST", "/live-events", "liveEvents.create"),
    (
        "v1.live-events.studio.guest-link.destroy",
        "DELETE",
        "/live-events/{liveEvent}/studio/guest-link",
        "liveEvents.revokeGuestLink",
    ),
    (
        "v1.live-events.studio.guest-link.store",
        "POST",
        "/live-events/{liveEvent}/studio/guest-link",
        "liveEvents.createGuestLink",
    ),
    ("v1.live-events.update", "PATCH", "/live-events/{liveEvent}", "liveEvents.update"),
    (
        "v1.live-streams.custom-fields.update",
        "PUT",
        "/live-streams/{liveStream}/custom-fields",
        "liveStreams.updateCustomFields",
    ),
    ("v1.live-streams.end", "POST", "/live-streams/{liveStream}/end", "liveStreams.end"),
    ("v1.live-streams.go-live", "POST", "/live-streams/{liveStream}/go-live", "liveStreams.goLive"),
    (
        "v1.live-streams.host-preview-grant.store",
        "POST",
        "/live-streams/{liveStream}/host-preview-grant",
        "liveStreams.hostPreviewGrant",
    ),
    ("v1.live-streams.index", "GET", "/live-streams", "liveStreams.list"),
    ("v1.live-streams.meeting", "POST", "/live-streams/meeting", "liveStreams.meeting"),
    (
        "v1.live-streams.no-recording.store",
        "POST",
        "/live-streams/{liveStream}/no-recording",
        "liveStreams.markNoRecording",
    ),
    ("v1.live-streams.playback.show", "GET", "/live-streams/{liveStream}/playback", "liveStreams.playback"),
    ("v1.live-streams.prepare", "POST", "/live-streams/{liveStream}/prepare", "liveStreams.prepare"),
    ("v1.live-streams.recording.update", "PUT", "/live-streams/{liveStream}/recording", "liveStreams.linkRecording"),
    (
        "v1.live-streams.restream-destinations.destroy",
        "DELETE",
        "/live-streams/{liveStream}/restream-destinations/{restreamDestination}",
        "liveStreams.removeRestreamDestination",
    ),
    (
        "v1.live-streams.restream-destinations.index",
        "GET",
        "/live-streams/{liveStream}/restream-destinations",
        "liveStreams.restreamDestinations",
    ),
    (
        "v1.live-streams.restream-destinations.store",
        "POST",
        "/live-streams/{liveStream}/restream-destinations",
        "liveStreams.addRestreamDestination",
    ),
    (
        "v1.live-streams.restream-destinations.update",
        "PATCH",
        "/live-streams/{liveStream}/restream-destinations/{restreamDestination}",
        "liveStreams.changeRestreamDestination",
    ),
    (
        "v1.live-streams.scheduled-start.update",
        "PUT",
        "/live-streams/{liveStream}/scheduled-start",
        "liveStreams.updateScheduledStart",
    ),
    ("v1.live-streams.show", "GET", "/live-streams/{liveStream}", "liveStreams.get"),
    ("v1.live-streams.store", "POST", "/live-streams", "liveStreams.reserve"),
    ("v1.operations.cancel", "POST", "/operations/{operation}/cancel", "operations.cancel"),
    ("v1.operations.show", "GET", "/operations/{operation}", "operations.get"),
    ("v1.renditions.show", "GET", "/renditions/{rendition}", "renditions.get"),
    ("v1.screenings.cancel", "POST", "/screenings/{screening}/cancel", "screenings.cancel"),
    ("v1.screenings.hls-links.index", "GET", "/screenings/{screening}/hls-links", "screenings.hlsLinks"),
    ("v1.screenings.hls-links.store", "POST", "/screenings/{screening}/hls-links", "screenings.createHlsLink"),
    ("v1.screenings.index", "GET", "/screenings", "screenings.list"),
    ("v1.screenings.playback.show", "GET", "/screenings/{screening}/playback", "screenings.playback"),
    ("v1.screenings.show", "GET", "/screenings/{screening}", "screenings.get"),
    ("v1.screenings.store", "POST", "/screenings", "screenings.create"),
    ("v1.screenings.update", "PATCH", "/screenings/{screening}", "screenings.update"),
    ("v1.search", "GET", "/search", "search.query"),
    ("v1.daily-rows.index", "GET", "/daily-rows", "stats.dailyRows"),
    ("v1.live-rows.index", "GET", "/live-rows", "stats.liveRows"),
    ("v1.videos.totals.show", "GET", "/videos/{video}/totals", "stats.totals"),
    ("v1.videos.viewers.index", "GET", "/videos/{video}/viewers", "stats.viewers"),
    ("v1.team.embed-origins", "GET", "/team/embed-origins", "team.embedOrigins"),
    ("v1.team.embed-origins.destroy", "DELETE", "/team/embed-origins", "team.removeEmbedOrigin"),
    ("v1.team.embed-origins.store", "POST", "/team/embed-origins", "team.addEmbedOrigin"),
    ("v1.team.overage-budget.show", "GET", "/team/overage-budget", "team.overageBudget"),
    ("v1.team.overage-budget.update", "PUT", "/team/overage-budget", "team.updateOverageBudgetCents"),
    ("v1.team.storage", "GET", "/team/storage", "team.storage"),
    ("v1.team.usage", "GET", "/team/usage", "team.usage"),
    ("v1.test-accounts.store", "POST", "/test-accounts", "testAccounts.create"),
    ("v1.uploads.cancel", "POST", "/uploads/{uploadSession}/cancel", "uploads.cancel"),
    ("v1.uploads.duplicate-check", "GET", "/uploads/duplicate-check", "uploads.checkDuplicate"),
    ("v1.uploads.finalize", "POST", "/uploads/{uploadSession}/finalize", "uploads.finalize"),
    ("v1.uploads.resume", "POST", "/uploads/{uploadSession}/resume", "uploads.resumeSession"),
    ("v1.uploads.show", "GET", "/uploads/{uploadSession}", "uploads.get"),
    ("v1.uploads.store", "POST", "/uploads", "uploads.createSession"),
    ("v1.tags.destroy", "DELETE", "/tags/{tag}", "videos.deleteTag"),
    ("v1.tags.index", "GET", "/tags", "videos.tags"),
    ("v1.tags.update", "PATCH", "/tags/{tag}", "videos.renameTag"),
    ("v1.videos.archive", "POST", "/videos/{video}/archive", "videos.archive"),
    (
        "v1.videos.captionTranslations.store",
        "POST",
        "/videos/{video}/caption-translations",
        "videos.requestCaptionTranslations",
    ),
    ("v1.videos.chapters.update", "PUT", "/videos/{video}/chapters", "videos.replaceChapters"),
    ("v1.videos.destroy", "DELETE", "/videos/{video}", "videos.delete"),
    ("v1.videos.folder.update", "PUT", "/videos/{video}/folder", "videos.moveToFolder"),
    ("v1.videos.index", "GET", "/videos", "videos.list"),
    ("v1.videos.playback.show", "GET", "/videos/{video}/playback", "videos.playback"),
    ("v1.videos.public-link.destroy", "DELETE", "/videos/{video}/public-link", "videos.turnOffPublicLink"),
    ("v1.videos.public-link.show", "GET", "/videos/{video}/public-link", "videos.publicLink"),
    ("v1.videos.public-link.update", "PUT", "/videos/{video}/public-link", "videos.turnOnPublicLink"),
    ("v1.videos.renditions.index", "GET", "/videos/{video}/renditions", "videos.renditions"),
    ("v1.videos.replaceSource", "POST", "/videos/{video}/replace-source", "videos.replaceSource"),
    ("v1.videos.reprocess", "POST", "/videos/{video}/reprocess", "videos.reprocess"),
    ("v1.videos.retranscribe", "POST", "/videos/{video}/retranscribe", "videos.retranscribe"),
    ("v1.videos.retryFailed", "POST", "/videos/{video}/retry-failed", "videos.retryFailed"),
    ("v1.videos.show", "GET", "/videos/{video}", "videos.get"),
    ("v1.videos.store", "POST", "/videos", "videos.create"),
    ("v1.videos.transcribeAnyway", "POST", "/videos/{video}/transcribe-anyway", "videos.transcribeAnyway"),
    ("v1.videos.transcript.export", "GET", "/videos/{video}/transcript/export", "videos.exportTranscript"),
    ("v1.videos.transcript.show", "GET", "/videos/{video}/transcript", "videos.transcript"),
    ("v1.videos.transcript.update", "PUT", "/videos/{video}/transcript", "videos.correctTranscript"),
    ("v1.videos.update", "PUT", "/videos/{video}", "videos.update"),
    ("v1.videos.watch-links.index", "GET", "/videos/{video}/watch-links", "videos.watchLinks"),
    ("v1.videos.watch-links.store", "POST", "/videos/{video}/watch-links", "videos.createWatchLink"),
    ("v1.watch-links.destroy", "DELETE", "/watch-links/{watchLink}", "videos.revokeWatchLink"),
    ("v1.watch-links.update", "PATCH", "/watch-links/{watchLink}", "videos.updateWatchLink"),
    ("v1.viewers.destroy", "DELETE", "/viewers/{viewerRef}", "viewers.delete"),
    ("v1.team.webhook.dead-letters.index", "GET", "/team/webhook/dead-letters", "webhookEndpoints.deadLetters"),
    (
        "v1.team.webhook.dead-letters.replay",
        "POST",
        "/team/webhook/dead-letters/{deadLetter}/replay",
        "webhookEndpoints.replayDeadLetter",
    ),
    (
        "v1.team.webhook.delivery-attempts.index",
        "GET",
        "/team/webhook/delivery-attempts",
        "webhookEndpoints.deliveryAttempts",
    ),
    ("v1.webhook-endpoints.destroy", "DELETE", "/webhook-endpoints/{webhookEndpoint}", "webhookEndpoints.delete"),
    ("v1.webhook-endpoints.index", "GET", "/webhook-endpoints", "webhookEndpoints.list"),
    (
        "v1.webhook-endpoints.secret.rotate",
        "POST",
        "/webhook-endpoints/{webhookEndpoint}/secret",
        "webhookEndpoints.rotateSecret",
    ),
    ("v1.webhook-endpoints.show", "GET", "/webhook-endpoints/{webhookEndpoint}", "webhookEndpoints.get"),
    ("v1.webhook-endpoints.store", "POST", "/webhook-endpoints", "webhookEndpoints.create"),
    ("v1.webhook-endpoints.update", "PUT", "/webhook-endpoints/{webhookEndpoint}", "webhookEndpoints.update"),
];

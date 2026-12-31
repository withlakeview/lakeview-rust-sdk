// Written by scripts/generate.py from api.json. Do not edit.

#[allow(unused_imports)]
use super::models::*;
#[allow(unused_imports)]
use crate::wire::{self, ToWire};
use serde_json::Value;

/// The filters of: Export a single Video as a list of presigned download URLs.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportsManifestForVideoQuery {
    /// `tiers`
    pub tiers: Option<Vec<ExportsManifestForVideoQueryTier>>,
}

impl ExportsManifestForVideoQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { tiers: None }
    }

    /// Sets `tiers`.
    #[must_use]
    pub fn tiers(mut self, value: Vec<ExportsManifestForVideoQueryTier>) -> Self {
        self.tiers = Some(value);
        self
    }
}

impl Default for ExportsManifestForVideoQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl ExportsManifestForVideoQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.tiers {
            if !value.is_empty() {
                q.push(("tiers".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: List Folders.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FoldersListQuery {
    /// `filter[parent_id]`
    pub parent_id: Option<String>,
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<FoldersListQueryInclude>>,
}

impl FoldersListQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { parent_id: None, include: None }
    }

    /// Sets `parent_id`.
    #[must_use]
    pub fn parent_id(mut self, value: impl Into<String>) -> Self {
        self.parent_id = Some(value.into());
        self
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<FoldersListQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for FoldersListQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl FoldersListQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.parent_id {
            q.push(("filter[parent_id]".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Move a Folder.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FoldersMoveQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<FoldersMoveQueryInclude>>,
}

impl FoldersMoveQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<FoldersMoveQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for FoldersMoveQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl FoldersMoveQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Retrieve a Folder.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FoldersGetQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<FoldersGetQueryInclude>>,
}

impl FoldersGetQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<FoldersGetQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for FoldersGetQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl FoldersGetQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Create a Folder.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FoldersCreateQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<FoldersCreateQueryInclude>>,
}

impl FoldersCreateQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<FoldersCreateQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for FoldersCreateQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl FoldersCreateQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Rename a Folder.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FoldersUpdateQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<FoldersUpdateQueryInclude>>,
}

impl FoldersUpdateQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<FoldersUpdateQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for FoldersUpdateQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl FoldersUpdateQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: List the caller's Live Events.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LiveEventsListQuery {
    /// Only events in this state: `scheduled`, `connecting`, `ready`, `live`, `interrupted`,
    /// `ended`, `replay_ready`, `cancelled` or `failed`.
    pub state: Option<LiveEventsListQueryState>,
    /// Only events that start on or after this UTC day, as `YYYY-MM-DD`.
    pub from: Option<String>,
    /// Only events that start on or before this UTC day, as `YYYY-MM-DD`.
    pub to: Option<String>,
}

impl LiveEventsListQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { state: None, from: None, to: None }
    }

    /// Sets `state`.
    #[must_use]
    pub fn state(mut self, value: LiveEventsListQueryState) -> Self {
        self.state = Some(value);
        self
    }

    /// Sets `from`.
    #[must_use]
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    /// Sets `to`.
    #[must_use]
    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }
}

impl Default for LiveEventsListQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveEventsListQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.state {
            q.push(("filter[state]".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.from {
            q.push(("filter[from]".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.to {
            q.push(("filter[to]".to_owned(), wire::query_value(value)));
        }
        q
    }
}

/// The filters of: Fetch playback credentials for a Live Stream.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LiveStreamsPlaybackQuery {
    /// Send `true` when the viewer's browser can play HLS only through its own player: it
    /// has neither Media Source Extensions nor Managed Media Source, like Safari on an
    /// iPhone before iOS 17.1. That player stops for good on a `realtime` stream's LL-HLS.
    /// The answer is then the stream's standard HLS on the viewing address, with no WHEP
    /// URL, while the stream has one. A `normal` stream answers the same either way.
    pub hls_copy: Option<bool>,
}

impl LiveStreamsPlaybackQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { hls_copy: None }
    }

    /// Sets `hls_copy`.
    #[must_use]
    pub fn hls_copy(mut self, value: bool) -> Self {
        self.hls_copy = Some(value);
        self
    }
}

impl Default for LiveStreamsPlaybackQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveStreamsPlaybackQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.hls_copy {
            q.push(("hls_copy".to_owned(), wire::query_bool(value)));
        }
        q
    }
}

/// The filters of: Cancel an Operation.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct OperationsCancelQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<OperationsCancelQueryInclude>>,
}

impl OperationsCancelQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<OperationsCancelQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for OperationsCancelQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationsCancelQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Poll an Operation.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct OperationsGetQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<OperationsGetQueryInclude>>,
}

impl OperationsGetQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<OperationsGetQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for OperationsGetQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationsGetQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Search video moments.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SearchQuery {
    /// `q`
    pub q: String,
    /// `video_id`
    pub video_id: Option<String>,
    /// `video_ids[]`
    pub video_ids: Option<Vec<String>>,
    /// `folder_id`
    pub folder_id: Option<String>,
    /// `language`
    pub language: Option<String>,
    /// `date_from`
    pub date_from: Option<String>,
    /// `date_to`
    pub date_to: Option<String>,
    /// `per_video_cap`
    pub per_video_cap: Option<i64>,
    /// `relax_dedup`
    pub relax_dedup: Option<bool>,
    /// `relax_cap`
    pub relax_cap: Option<bool>,
}

impl SearchQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(q: impl Into<String>) -> Self {
        Self {
            q: q.into(),
            video_id: None,
            video_ids: None,
            folder_id: None,
            language: None,
            date_from: None,
            date_to: None,
            per_video_cap: None,
            relax_dedup: None,
            relax_cap: None,
        }
    }

    /// Sets `video_id`.
    #[must_use]
    pub fn video_id(mut self, value: impl Into<String>) -> Self {
        self.video_id = Some(value.into());
        self
    }

    /// Sets `video_ids`.
    #[must_use]
    pub fn video_ids(mut self, value: Vec<String>) -> Self {
        self.video_ids = Some(value);
        self
    }

    /// Sets `folder_id`.
    #[must_use]
    pub fn folder_id(mut self, value: impl Into<String>) -> Self {
        self.folder_id = Some(value.into());
        self
    }

    /// Sets `language`.
    #[must_use]
    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    /// Sets `date_from`.
    #[must_use]
    pub fn date_from(mut self, value: impl Into<String>) -> Self {
        self.date_from = Some(value.into());
        self
    }

    /// Sets `date_to`.
    #[must_use]
    pub fn date_to(mut self, value: impl Into<String>) -> Self {
        self.date_to = Some(value.into());
        self
    }

    /// Sets `per_video_cap`.
    #[must_use]
    pub fn per_video_cap(mut self, value: i64) -> Self {
        self.per_video_cap = Some(value);
        self
    }

    /// Sets `relax_dedup`.
    #[must_use]
    pub fn relax_dedup(mut self, value: bool) -> Self {
        self.relax_dedup = Some(value);
        self
    }

    /// Sets `relax_cap`.
    #[must_use]
    pub fn relax_cap(mut self, value: bool) -> Self {
        self.relax_cap = Some(value);
        self
    }
}

impl SearchQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        q.push(("q".to_owned(), wire::query_value(&self.q)));
        if let Some(value) = &self.video_id {
            q.push(("video_id".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.video_ids {
            for item in value.iter() {
                q.push(("video_ids[]".to_owned(), item.clone()));
            }
        }
        if let Some(value) = &self.folder_id {
            q.push(("folder_id".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.language {
            q.push(("language".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.date_from {
            q.push(("date_from".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.date_to {
            q.push(("date_to".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.per_video_cap {
            q.push(("per_video_cap".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.relax_dedup {
            q.push(("relax_dedup".to_owned(), wire::query_bool(value)));
        }
        if let Some(value) = &self.relax_cap {
            q.push(("relax_cap".to_owned(), wire::query_bool(value)));
        }
        q
    }
}

/// The filters of: List Daily Rows.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StatsDailyRowsQuery {
    /// The first UTC day, as `YYYY-MM-DD`.
    pub from: Option<String>,
    /// The last UTC day, as `YYYY-MM-DD`. At most yesterday, because today is not finished.
    pub to: Option<String>,
    /// Only rows that changed after this time, and rows of a finished day that had not
    /// ended yet at this time. May be combined with a date range; a row must then match
    /// both. A late watch summary changes a row up to 2 days after its day, so poll with
    /// the time of your last read.
    pub changed_since: Option<String>,
}

impl StatsDailyRowsQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { from: None, to: None, changed_since: None }
    }

    /// Sets `from`.
    #[must_use]
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    /// Sets `to`.
    #[must_use]
    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// Sets `changed_since`.
    #[must_use]
    pub fn changed_since(mut self, value: impl Into<String>) -> Self {
        self.changed_since = Some(value.into());
        self
    }
}

impl Default for StatsDailyRowsQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl StatsDailyRowsQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.from {
            q.push(("filter[from]".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.to {
            q.push(("filter[to]".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.changed_since {
            q.push(("filter[changed_since]".to_owned(), wire::query_value(value)));
        }
        q
    }
}

/// The filters of: List Live Rows.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StatsLiveRowsQuery {
    /// The first UTC day, as `YYYY-MM-DD`.
    pub from: Option<String>,
    /// The last UTC day, as `YYYY-MM-DD`. At most yesterday, because today is not finished.
    pub to: Option<String>,
    /// Only rows that changed after this time, and rows of a finished day that had not
    /// ended yet at this time. May be combined with a date range; a row must then match
    /// both. Poll with the time of your last read.
    pub changed_since: Option<String>,
    /// Only the rows of this Live Stream.
    pub live_stream_id: Option<String>,
}

impl StatsLiveRowsQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { from: None, to: None, changed_since: None, live_stream_id: None }
    }

    /// Sets `from`.
    #[must_use]
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    /// Sets `to`.
    #[must_use]
    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// Sets `changed_since`.
    #[must_use]
    pub fn changed_since(mut self, value: impl Into<String>) -> Self {
        self.changed_since = Some(value.into());
        self
    }

    /// Sets `live_stream_id`.
    #[must_use]
    pub fn live_stream_id(mut self, value: impl Into<String>) -> Self {
        self.live_stream_id = Some(value.into());
        self
    }
}

impl Default for StatsLiveRowsQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl StatsLiveRowsQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.from {
            q.push(("filter[from]".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.to {
            q.push(("filter[to]".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.changed_since {
            q.push(("filter[changed_since]".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.live_stream_id {
            q.push(("filter[live_stream_id]".to_owned(), wire::query_value(value)));
        }
        q
    }
}

/// The filters of: List a Video's Viewer Rows.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StatsViewersQuery {
    /// Only the row of this viewer: the `viewer_ref` your page passed to the player.
    pub viewer_ref: Option<String>,
    /// Only rows that changed after this time. A row changes when a nightly count adds
    /// to one of its numbers, so poll with the time of your last read.
    pub changed_since: Option<String>,
}

impl StatsViewersQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { viewer_ref: None, changed_since: None }
    }

    /// Sets `viewer_ref`.
    #[must_use]
    pub fn viewer_ref(mut self, value: impl Into<String>) -> Self {
        self.viewer_ref = Some(value.into());
        self
    }

    /// Sets `changed_since`.
    #[must_use]
    pub fn changed_since(mut self, value: impl Into<String>) -> Self {
        self.changed_since = Some(value.into());
        self
    }
}

impl Default for StatsViewersQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl StatsViewersQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.viewer_ref {
            q.push(("filter[viewer_ref]".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.changed_since {
            q.push(("filter[changed_since]".to_owned(), wire::query_value(value)));
        }
        q
    }
}

/// The filters of: Finalize an Upload Session.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UploadsFinalizeQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<UploadsFinalizeQueryInclude>>,
}

impl UploadsFinalizeQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<UploadsFinalizeQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for UploadsFinalizeQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl UploadsFinalizeQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Archive a Video.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideosArchiveQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<VideosArchiveQueryInclude>>,
}

impl VideosArchiveQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<VideosArchiveQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for VideosArchiveQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl VideosArchiveQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Move a Video to a Folder.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideosMoveToFolderQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<VideosMoveToFolderQueryInclude>>,
}

impl VideosMoveToFolderQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<VideosMoveToFolderQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for VideosMoveToFolderQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl VideosMoveToFolderQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: List Videos.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideosListQuery {
    /// `filter[folder_id]`
    pub folder_id: Option<String>,
    /// Pass `true` with a Folder id in `filter\[folder_id\]` to also list the Videos in
    /// every Folder inside it, at any depth.
    pub include_subfolders: Option<bool>,
    /// Comma-separated tags. Lists only the Videos that have every one of them. Each tag
    /// is cleaned the same way as when it is saved, so `Product Demo` finds `product-demo`.
    /// Up to 20 tags, each at most 50 characters.
    pub tags: Option<Vec<String>>,
    /// Comma-separated custom field keys. Lists only the Videos that have no value set
    /// for any of them.
    pub custom_fields_missing: Option<Vec<String>>,
    /// Pass `true` to list only the Videos with custom fields that do not match their
    /// field schema, the ones named in a Video's `not_matching_fields`.
    pub not_matching_fields: Option<bool>,
    /// Lists only the Videos whose title contains this text. Case is ignored, and `%`
    /// and `_` match as typed.
    pub search: Option<String>,
    /// Pass `ready` to list only the Videos that can play now, the ones whose `status` is
    /// `ready`.
    pub status: Option<VideosListQueryStatus>,
    /// Comma-separated ways a Video arrived: `uploaded`, `imported` or `live`. Lists only
    /// the Videos that arrived one of these ways, so `uploaded,imported` lists every
    /// Video that is not a live recording.
    pub origin: Option<Vec<VideosListQueryOrigin>>,
    /// Put a custom field key in place of `\<key>`. Lists only the Videos whose field equals the value, or has it among its values for a field that takes several. Send it for several keys, or as `filter\[custom_fields.\<key>\]\[\]` more than once for one key, and a Video must match them all.
    pub custom_fields: Option<std::collections::BTreeMap<String, String>>,
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<VideosListQueryInclude>>,
}

impl VideosListQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self {
            folder_id: None,
            include_subfolders: None,
            tags: None,
            custom_fields_missing: None,
            not_matching_fields: None,
            search: None,
            status: None,
            origin: None,
            custom_fields: None,
            include: None,
        }
    }

    /// Sets `folder_id`.
    #[must_use]
    pub fn folder_id(mut self, value: impl Into<String>) -> Self {
        self.folder_id = Some(value.into());
        self
    }

    /// Sets `include_subfolders`.
    #[must_use]
    pub fn include_subfolders(mut self, value: bool) -> Self {
        self.include_subfolders = Some(value);
        self
    }

    /// Sets `tags`.
    #[must_use]
    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    /// Sets `custom_fields_missing`.
    #[must_use]
    pub fn custom_fields_missing(mut self, value: Vec<String>) -> Self {
        self.custom_fields_missing = Some(value);
        self
    }

    /// Sets `not_matching_fields`.
    #[must_use]
    pub fn not_matching_fields(mut self, value: bool) -> Self {
        self.not_matching_fields = Some(value);
        self
    }

    /// Sets `search`.
    #[must_use]
    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    /// Sets `status`.
    #[must_use]
    pub fn status(mut self, value: VideosListQueryStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Sets `origin`.
    #[must_use]
    pub fn origin(mut self, value: Vec<VideosListQueryOrigin>) -> Self {
        self.origin = Some(value);
        self
    }

    /// Sets `custom_fields`.
    #[must_use]
    pub fn custom_fields(mut self, value: std::collections::BTreeMap<String, String>) -> Self {
        self.custom_fields = Some(value);
        self
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<VideosListQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for VideosListQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl VideosListQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.folder_id {
            q.push(("filter[folder_id]".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.include_subfolders {
            if *value {
                q.push(("filter[include_subfolders]".to_owned(), "true".to_owned()));
            }
        }
        if let Some(value) = &self.tags {
            if !value.is_empty() {
                q.push(("filter[tags]".to_owned(), wire::query_list(value)));
            }
        }
        if let Some(value) = &self.custom_fields_missing {
            if !value.is_empty() {
                q.push(("filter[custom_fields_missing]".to_owned(), wire::query_list(value)));
            }
        }
        if let Some(value) = &self.not_matching_fields {
            if *value {
                q.push(("filter[not_matching_fields]".to_owned(), "true".to_owned()));
            }
        }
        if let Some(value) = &self.search {
            q.push(("filter[search]".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.status {
            q.push(("filter[status]".to_owned(), wire::query_value(value)));
        }
        if let Some(value) = &self.origin {
            if !value.is_empty() {
                q.push(("filter[origin]".to_owned(), wire::query_list(value)));
            }
        }
        if let Some(value) = &self.custom_fields {
            for (key, item) in value.iter() {
                q.push((format!("filter[custom_fields.{key}]"), item.clone()));
            }
        }
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Fetch playback credentials for a Video.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideosPlaybackQuery {
    /// Your own id for the viewer, carried in the Playback Token: 1 to 200 printable ASCII
    /// characters other than `"` and `\`. A value that breaks these rules is dropped, and
    /// the token then carries no ref.
    pub viewer_ref: Option<String>,
}

impl VideosPlaybackQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { viewer_ref: None }
    }

    /// Sets `viewer_ref`.
    #[must_use]
    pub fn viewer_ref(mut self, value: impl Into<String>) -> Self {
        self.viewer_ref = Some(value.into());
        self
    }
}

impl Default for VideosPlaybackQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl VideosPlaybackQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.viewer_ref {
            q.push(("viewer_ref".to_owned(), wire::query_value(value)));
        }
        q
    }
}

/// The filters of: Replace a Video's Source.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideosReplaceSourceQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<VideosReplaceSourceQueryInclude>>,
}

impl VideosReplaceSourceQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<VideosReplaceSourceQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for VideosReplaceSourceQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl VideosReplaceSourceQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Reprocess a Video.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideosReprocessQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<VideosReprocessQueryInclude>>,
}

impl VideosReprocessQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<VideosReprocessQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for VideosReprocessQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl VideosReprocessQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Transcribe a Video again.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideosRetranscribeQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<VideosRetranscribeQueryInclude>>,
}

impl VideosRetranscribeQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<VideosRetranscribeQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for VideosRetranscribeQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl VideosRetranscribeQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Retry a Video's failed stages.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideosRetryFailedQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<VideosRetryFailedQueryInclude>>,
}

impl VideosRetryFailedQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<VideosRetryFailedQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for VideosRetryFailedQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl VideosRetryFailedQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Retrieve a Video.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideosGetQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<VideosGetQueryInclude>>,
}

impl VideosGetQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<VideosGetQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for VideosGetQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl VideosGetQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Create a Video.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideosCreateQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<VideosCreateQueryInclude>>,
}

impl VideosCreateQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<VideosCreateQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for VideosCreateQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl VideosCreateQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Transcribe a Video anyway.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideosTranscribeAnywayQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<VideosTranscribeAnywayQueryInclude>>,
}

impl VideosTranscribeAnywayQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<VideosTranscribeAnywayQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for VideosTranscribeAnywayQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl VideosTranscribeAnywayQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// The filters of: Update a Video's metadata.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideosUpdateQuery {
    /// The related resources to return in `included`, separated by commas. Any other name is a 422 `validation_failed` error on `include`.
    pub include: Option<Vec<VideosUpdateQueryInclude>>,
}

impl VideosUpdateQuery {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { include: None }
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, value: Vec<VideosUpdateQueryInclude>) -> Self {
        self.include = Some(value);
        self
    }
}

impl Default for VideosUpdateQuery {
    fn default() -> Self {
        Self::new()
    }
}

impl VideosUpdateQuery {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        if let Some(value) = &self.include {
            if !value.is_empty() {
                q.push(("include".to_owned(), wire::query_list(value)));
            }
        }
        q
    }
}

/// A person the caller signs up for a live event, as if they had filled in its sign-up page.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AddLiveEventRegistration {
    /// The person's first name. At most 255 characters.
    pub first_name: String,
    /// The person's last name. At most 255 characters.
    pub last_name: String,
    /// The person's email. One registration per email: adding the same email again returns
    /// the registration already there.
    pub email: String,
    /// Whether Lakeview emails the person their confirmation, with the join link, and the
    /// reminders before the start. Send `false` when you send your own. Defaults to `true`.
    pub notify: Option<bool>,
}

impl AddLiveEventRegistration {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(first_name: impl Into<String>, last_name: impl Into<String>, email: impl Into<String>) -> Self {
        Self { first_name: first_name.into(), last_name: last_name.into(), email: email.into(), notify: None }
    }

    /// Sets `notify`.
    #[must_use]
    pub fn notify(mut self, value: bool) -> Self {
        self.notify = Some(value);
        self
    }
}

impl ToWire for AddLiveEventRegistration {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("first_name".to_owned(), self.first_name.to_wire());
        o.insert("last_name".to_owned(), self.last_name.to_wire());
        o.insert("email".to_owned(), self.email.to_wire());
        if let Some(value) = &self.notify {
            o.insert("notify".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// A place the Live Stream's feed is also pushed to.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AddRestreamDestination {
    /// A name for the destination, shown to the host. At most 255 characters.
    pub label: String,
    /// The platform: `linkedin`, `youtube`, `facebook` or `other`.
    pub platform: RestreamPlatform,
    /// The platform's ingest address. It must start with `rtmp://` or `rtmps://`.
    pub url: String,
    /// The platform's stream key. It is stored encrypted and never shown again.
    pub stream_key: crate::Secret,
}

impl AddRestreamDestination {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(
        label: impl Into<String>,
        platform: RestreamPlatform,
        url: impl Into<String>,
        stream_key: crate::Secret,
    ) -> Self {
        Self { label: label.into(), platform, url: url.into(), stream_key }
    }
}

impl ToWire for AddRestreamDestination {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("label".to_owned(), self.label.to_wire());
        o.insert("platform".to_owned(), self.platform.to_wire());
        o.insert("url".to_owned(), self.url.to_wire());
        o.insert("stream_key".to_owned(), self.stream_key.to_wire());
        Value::Object(o)
    }
}

/// The Allow download choice of a link that was already made. Nothing else on a link can be changed.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AllowsDownload {
    /// True lets anyone who has the link also save the source file of each Video it covers,
    /// with no login. It needs a paid plan, and a link with a `viewer_watermark` cannot have
    /// it. False makes the link for watching only, and is accepted on every plan.
    pub allows_download: bool,
}

impl AllowsDownload {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(allows_download: bool) -> Self {
        Self { allows_download }
    }
}

impl ToWire for AllowsDownload {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("allows_download".to_owned(), self.allows_download.to_wire());
        Value::Object(o)
    }
}

/// The display label and language of one of a Video's audio tracks. Changing them changes
/// nothing else: the fields that identify the track (`key`, `source_stream_index`,
/// `is_primary`) can't be set here, and the track's files stay where they are.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AudioTrackRelabel {
    /// The name shown in the player's audio menu. Leave it out to keep the current label,
    /// or send null to clear it.
    pub label: Option<Option<String>>,
    /// The track's language, as a known language tag such as `en` or `pt-BR`. Leave it out
    /// to keep the current language, or send null to clear it.
    pub language: Option<Option<String>>,
}

impl AudioTrackRelabel {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { label: None, language: None }
    }

    /// Sets `label`. Pass `None` to send null.
    #[must_use]
    pub fn label(mut self, value: Option<String>) -> Self {
        self.label = Some(value);
        self
    }

    /// Sets `language`. Pass `None` to send null.
    #[must_use]
    pub fn language(mut self, value: Option<String>) -> Self {
        self.language = Some(value);
        self
    }
}

impl Default for AudioTrackRelabel {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for AudioTrackRelabel {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.label {
            o.insert("label".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.language {
            o.insert("language".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Send only the fields that change.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ChangeRestreamDestination {
    /// A name for the destination, shown to the host. At most 255 characters.
    pub label: Option<String>,
    /// The platform's ingest address. It must start with `rtmp://` or `rtmps://`.
    pub url: Option<String>,
    /// A new stream key, replacing the old one. It is stored encrypted and never shown.
    pub stream_key: Option<crate::Secret>,
}

impl ChangeRestreamDestination {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { label: None, url: None, stream_key: None }
    }

    /// Sets `label`.
    #[must_use]
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    /// Sets `url`.
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Sets `stream_key`.
    #[must_use]
    pub fn stream_key(mut self, value: crate::Secret) -> Self {
        self.stream_key = Some(value);
        self
    }
}

impl Default for ChangeRestreamDestination {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for ChangeRestreamDestination {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.label {
            o.insert("label".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.url {
            o.insert("url".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.stream_key {
            o.insert("stream_key".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Starts an upload of an extra audio file for an existing Video, such as a dub in another
/// language or a cleaner mix. Once uploaded, it is encoded as an HLS audio Rendition that
/// viewers can switch to while the Video plays.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateAudioTrackUpload {
    /// The name of the audio file on your device, at most 255 characters.
    pub file_name: String,
    /// The file's size in bytes, from 1 byte up to 100 GiB.
    pub file_size: i64,
    /// The file's MIME type.
    pub content_type: AudioTrackMimeType,
    /// The SHA-256 of the file, as 64 lowercase hex characters. Optional.
    pub content_hash: Option<Option<String>>,
}

impl CreateAudioTrackUpload {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(file_name: impl Into<String>, file_size: i64, content_type: AudioTrackMimeType) -> Self {
        Self { file_name: file_name.into(), file_size, content_type, content_hash: None }
    }

    /// Sets `content_hash`. Pass `None` to send null.
    #[must_use]
    pub fn content_hash(mut self, value: Option<String>) -> Self {
        self.content_hash = Some(value);
        self
    }
}

impl ToWire for CreateAudioTrackUpload {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("file_name".to_owned(), self.file_name.to_wire());
        o.insert("file_size".to_owned(), self.file_size.to_wire());
        o.insert("content_type".to_owned(), self.content_type.to_wire());
        if let Some(value) = &self.content_hash {
            o.insert("content_hash".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// A caption file you upload: its language tag and a WebVTT or SubRip file. The dashboard
/// accepts the same body.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateCaption {
    /// The caption's language, as a BCP-47 style tag: two or three letters, then optional
    /// parts after hyphens, such as `en`, `en-US` or `zh-Hant`. At most 35 characters.
    pub language: String,
    /// The caption file, at most 5 MB. It must be WebVTT (`.vtt`) or SubRip (`.srt`), judged
    /// by the file's extension, and hold at least one cue. An `.srt` file is converted to
    /// WebVTT.
    pub file: crate::FilePart,
}

impl CreateCaption {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(language: impl Into<String>, file: crate::FilePart) -> Self {
        Self { language: language.into(), file }
    }
}

impl CreateCaption {
    pub(crate) fn to_form(&self) -> crate::http::Form {
        let mut form = crate::http::Form::new();
        form.text("language", &self.language);
        form.file("file", &self.file);
        form
    }
}

/// Exports everything you own as a list of presigned download URLs.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateExport {
    /// What to add to the export besides the Sources, which are always included along with
    /// the Assets a person uploaded. `renditions` adds the encoded Renditions and `assets`
    /// adds the Assets Lakeview generated. Leave it out for Sources only.
    pub tiers: Option<Vec<CreateExportTier>>,
}

impl CreateExport {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { tiers: None }
    }

    /// Sets `tiers`.
    #[must_use]
    pub fn tiers(mut self, value: Vec<CreateExportTier>) -> Self {
        self.tiers = Some(value);
        self
    }
}

impl Default for CreateExport {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for CreateExport {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.tiers {
            o.insert("tiers".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Creates a Folder at the top level, or inside `parent_id`, which must be one of your own
/// Folders. The name is stored in slug form. Asking for a name that already
/// exists in the same place returns that Folder instead of making a second one.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateFolder {
    /// The Folder's name, at most 255 characters. It is stored in slug form: lowercase ASCII,
    /// punctuation removed, and spaces and underscores turned into hyphens, so `Product demos`
    /// becomes `product-demos`. A name with nothing left after that is refused. If a Folder with
    /// this name already exists in the same place, that Folder is returned.
    pub name: String,
    /// The Folder to create this one inside, which must be one of your Folders. Send null,
    /// or leave it out, to create it at the top level of the library.
    pub parent_id: Option<Option<String>>,
}

impl CreateFolder {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), parent_id: None }
    }

    /// Sets `parent_id`. Pass `None` to send null.
    #[must_use]
    pub fn parent_id(mut self, value: Option<String>) -> Self {
        self.parent_id = Some(value);
        self
    }
}

impl ToWire for CreateFolder {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("name".to_owned(), self.name.to_wire());
        if let Some(value) = &self.parent_id {
            o.insert("parent_id".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// A link that lets anyone who has it watch every Video in a Folder, and in the Folders inside
/// it, without signing in.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateFolderShareLink {
    /// A name for the Folder Share Link, to tell your links apart. At most 255 characters, or null for
    /// no name.
    pub label: Option<Option<String>>,
    /// True lets anyone who has the link also save the source file of each Video in the Folder
    /// and in the Folders inside it, with no login. Defaults to false, which is for watching
    /// only. It needs a paid plan. A recording whose file can hold more than viewers saw is for
    /// watching only through every link.
    pub allows_download: Option<bool>,
    /// How long the link keeps opening, counted from now: `1h`, `24h`, `7d` or `30d`, or
    /// `none` for a link that never expires. It is a preset choice, not a date. On the Free
    /// plan only `1h` and `24h` are accepted.
    pub expiry: WatchLinkExpiry,
}

impl CreateFolderShareLink {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(expiry: WatchLinkExpiry) -> Self {
        Self { label: None, allows_download: None, expiry }
    }

    /// Sets `label`. Pass `None` to send null.
    #[must_use]
    pub fn label(mut self, value: Option<String>) -> Self {
        self.label = Some(value);
        self
    }

    /// Sets `allows_download`.
    #[must_use]
    pub fn allows_download(mut self, value: bool) -> Self {
        self.allows_download = Some(value);
        self
    }
}

impl ToWire for CreateFolderShareLink {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.label {
            o.insert("label".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.allows_download {
            o.insert("allows_download".to_owned(), value.to_wire());
        }
        o.insert("expiry".to_owned(), self.expiry.to_wire());
        Value::Object(o)
    }
}

/// An HLS link: an address outside players play a playlist or a channel from.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateHlsLink {
    /// A name for the link, such as who you gave it to, to tell your links apart. At most
    /// 255 characters, or null for no name.
    pub label: Option<Option<String>>,
    /// How long the link keeps playing, counted from now: `1h`, `24h`, `7d` or `30d`, or
    /// `none` for a link that never expires. It is a preset choice, not a date.
    pub expiry: WatchLinkExpiry,
}

impl CreateHlsLink {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(expiry: WatchLinkExpiry) -> Self {
        Self { label: None, expiry }
    }

    /// Sets `label`. Pass `None` to send null.
    #[must_use]
    pub fn label(mut self, value: Option<String>) -> Self {
        self.label = Some(value);
        self
    }
}

impl ToWire for CreateHlsLink {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.label {
            o.insert("label".to_owned(), value.to_wire());
        }
        o.insert("expiry".to_owned(), self.expiry.to_wire());
        Value::Object(o)
    }
}

/// Creates a Video from a file at a URL you control, such as your own CDN or bucket. Lakeview
/// fetches the file the same way it fetches from a connected storage account.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateImport {
    /// The address to pull the video from: an `http` or `https` URL of at most 1024
    /// characters. An address on a private or internal network is refused.
    pub url: crate::Secret,
}

impl CreateImport {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(url: crate::Secret) -> Self {
        Self { url }
    }
}

impl ToWire for CreateImport {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("url".to_owned(), self.url.to_wire());
        Value::Object(o)
    }
}

/// Streams a meeting live. You send the meeting URL, the layout to capture, and when to start;
/// you never send a stream key. Lakeview works out the meeting platform from the URL. With
/// `now`, the meeting goes live straight away. With `scheduled`, it goes live at
/// `scheduled_start_at`, which must be in the future. `restream_from` carries the restream
/// destinations of an earlier stream over to the new one. `screen_share` says where the
/// participants' video goes while someone shares their screen. `in_english` says whether the call
/// is in English: only an English call gets a live transcript. Whether your plan allows meeting streams is
/// checked when the stream is reserved, not during validation.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateMeetingBridge {
    /// The name of the Live Stream the meeting feeds, shown on its watch page. At most 255
    /// characters.
    pub title: String,
    /// The meeting's join link: a Zoom, Microsoft Teams or Google Meet link of at most 2048
    /// characters. Any other link returns a 422.
    pub meeting_url: crate::Secret,
    /// How the meeting is shown: `speaker` shows whoever is talking, `gallery` shows everyone
    /// in a grid. It can't be changed once the stream is running.
    pub layout: MeetingBridgeLayout,
    /// When to start: `now`, or `scheduled` for the time in `scheduled_start_at`.
    pub start: MeetingStart,
    /// When to start, as an ISO 8601 date in the future. Required when `start` is
    /// `scheduled`.
    pub scheduled_start_at: Option<Option<String>>,
    /// How long you plan to stream, in minutes, from `scheduled_start_at`, when `start` is `scheduled`. A booking holds
    /// room on a live server for this long and 2 hours more, and moving or lengthening it checks that room
    /// again. Defaults to 60, and can be no longer than the longest recording your plan
    /// keeps. A stream still live after those 2 hours, or after that longest
    /// recording, is cut off.
    pub planned_minutes: Option<Option<i64>>,
    /// Expected concurrent viewers for a scheduled meeting, up to your Team's realtime limit.
    pub expected_viewers: Option<Option<i64>>,
    /// Whether the call is in English. Live transcription only understands English, so
    /// only an English call gets a transcript while it is live. Captions for any other
    /// call are made from the recording afterwards, in the language spoken.
    pub in_english: bool,
    /// Confirms that the people in the call are told that it is
    /// recorded and shown live. Lakeview keeps who confirmed it and when, and the bot also
    /// writes it in the call's chat when it joins. Send `true` once you have told them, or
    /// will before the call. `false` returns a 422. A booking without this field still
    /// works and counts as not confirmed.
    pub participants_told: Option<bool>,
    /// The id of an earlier Live Stream of yours. Its restream destinations are copied to
    /// the new stream, stream keys included, so a moved event keeps pushing to the same
    /// places. The earlier stream may have ended. One with no destinations copies nothing.
    pub restream_from: Option<Option<String>>,
    /// `screen_share`
    pub screen_share: Option<Option<MeetingBridgeScreenShare>>,
    /// The id of the field schema the Live Stream's custom fields follow, from
    /// `GET /v1/field-schemas`. Leave it out to use your Team's default schema.
    pub field_schema_id: Option<String>,
    /// The Live Stream's custom field values, by field key. Each value must fit its field in
    /// the schema: text for a text field, a number for a number field, true or false for a
    /// yes or no field, one of the choices for a choice field, and a list for a field that
    /// takes several values. A value that does not fit returns a 422 that names the field.
    /// Required when you send `field_schema_id`.
    pub custom_fields: Option<serde_json::Map<String, serde_json::Value>>,
}

impl CreateMeetingBridge {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(
        title: impl Into<String>,
        meeting_url: crate::Secret,
        layout: MeetingBridgeLayout,
        start: MeetingStart,
        in_english: bool,
    ) -> Self {
        Self {
            title: title.into(),
            meeting_url,
            layout,
            start,
            scheduled_start_at: None,
            planned_minutes: None,
            expected_viewers: None,
            in_english,
            participants_told: None,
            restream_from: None,
            screen_share: None,
            field_schema_id: None,
            custom_fields: None,
        }
    }

    /// Sets `scheduled_start_at`. Pass `None` to send null.
    #[must_use]
    pub fn scheduled_start_at(mut self, value: Option<String>) -> Self {
        self.scheduled_start_at = Some(value);
        self
    }

    /// Sets `planned_minutes`. Pass `None` to send null.
    #[must_use]
    pub fn planned_minutes(mut self, value: Option<i64>) -> Self {
        self.planned_minutes = Some(value);
        self
    }

    /// Sets `expected_viewers`. Pass `None` to send null.
    #[must_use]
    pub fn expected_viewers(mut self, value: Option<i64>) -> Self {
        self.expected_viewers = Some(value);
        self
    }

    /// Sets `participants_told`.
    #[must_use]
    pub fn participants_told(mut self, value: bool) -> Self {
        self.participants_told = Some(value);
        self
    }

    /// Sets `restream_from`. Pass `None` to send null.
    #[must_use]
    pub fn restream_from(mut self, value: Option<String>) -> Self {
        self.restream_from = Some(value);
        self
    }

    /// Sets `screen_share`. Pass `None` to send null.
    #[must_use]
    pub fn screen_share(mut self, value: Option<MeetingBridgeScreenShare>) -> Self {
        self.screen_share = Some(value);
        self
    }

    /// Sets `field_schema_id`.
    #[must_use]
    pub fn field_schema_id(mut self, value: impl Into<String>) -> Self {
        self.field_schema_id = Some(value.into());
        self
    }

    /// Sets `custom_fields`.
    #[must_use]
    pub fn custom_fields(mut self, value: serde_json::Map<String, serde_json::Value>) -> Self {
        self.custom_fields = Some(value);
        self
    }
}

impl ToWire for CreateMeetingBridge {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("title".to_owned(), self.title.to_wire());
        o.insert("meeting_url".to_owned(), self.meeting_url.to_wire());
        o.insert("layout".to_owned(), self.layout.to_wire());
        o.insert("start".to_owned(), self.start.to_wire());
        if let Some(value) = &self.scheduled_start_at {
            o.insert("scheduled_start_at".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.planned_minutes {
            o.insert("planned_minutes".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.expected_viewers {
            o.insert("expected_viewers".to_owned(), value.to_wire());
        }
        o.insert("in_english".to_owned(), self.in_english.to_wire());
        if let Some(value) = &self.participants_told {
            o.insert("participants_told".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.restream_from {
            o.insert("restream_from".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.screen_share {
            o.insert("screen_share".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.field_schema_id {
            o.insert("field_schema_id".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.custom_fields {
            o.insert("custom_fields".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// A premiere names one Video in `video_id`; a channel, a playlist or any longer list names them
/// in `items`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateScreening {
    /// The Screening's name, shown on its page and embed. At most 255 characters.
    pub title: String,
    /// The words shown where a live stream shows its LIVE pill, 1 to 40 characters. Null or
    /// left out shows "Pre-recorded".
    pub label: Option<Option<String>>,
    /// When the first Video starts, in UTC. Null or left out starts it now. A playlist
    /// takes none.
    pub starts_at: Option<Option<String>>,
    /// False for a playlist: each viewer plays it from its first Video, with no clock, no
    /// start time and no `screening.*` webhooks, and outside players play it through its
    /// HLS links. Defaults to true. A playlist never counts against the plan's looping
    /// Screenings, and the scheduler never ends it.
    pub clock: Option<bool>,
    /// True for a 24/7 channel, which starts its list again after its last Video. Defaults
    /// to false. The Pro plan keeps one looping Screening scheduled or playing at a time.
    pub loops: Option<bool>,
    /// The one Video a premiere plays. Send this or `items`, not both.
    pub video_id: Option<Option<String>>,
    /// The Videos to play, in order. Each must be a Video of your Team that is ready to play
    /// and has a length. A Video may appear more than once. At most 500.
    pub items: Option<Vec<CreateScreeningItem>>,
}

impl CreateScreening {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            label: None,
            starts_at: None,
            clock: None,
            loops: None,
            video_id: None,
            items: None,
        }
    }

    /// Sets `label`. Pass `None` to send null.
    #[must_use]
    pub fn label(mut self, value: Option<String>) -> Self {
        self.label = Some(value);
        self
    }

    /// Sets `starts_at`. Pass `None` to send null.
    #[must_use]
    pub fn starts_at(mut self, value: Option<String>) -> Self {
        self.starts_at = Some(value);
        self
    }

    /// Sets `clock`.
    #[must_use]
    pub fn clock(mut self, value: bool) -> Self {
        self.clock = Some(value);
        self
    }

    /// Sets `loops`.
    #[must_use]
    pub fn loops(mut self, value: bool) -> Self {
        self.loops = Some(value);
        self
    }

    /// Sets `video_id`. Pass `None` to send null.
    #[must_use]
    pub fn video_id(mut self, value: Option<String>) -> Self {
        self.video_id = Some(value);
        self
    }

    /// Sets `items`.
    #[must_use]
    pub fn items(mut self, value: Vec<CreateScreeningItem>) -> Self {
        self.items = Some(value);
        self
    }
}

impl ToWire for CreateScreening {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("title".to_owned(), self.title.to_wire());
        if let Some(value) = &self.label {
            o.insert("label".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.starts_at {
            o.insert("starts_at".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.clock {
            o.insert("clock".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.loops {
            o.insert("loops".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.video_id {
            o.insert("video_id".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.items {
            o.insert("items".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Create screening item.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateScreeningItem {
    /// `video_id`
    pub video_id: String,
}

impl CreateScreeningItem {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(video_id: impl Into<String>) -> Self {
        Self { video_id: video_id.into() }
    }
}

impl ToWire for CreateScreeningItem {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("video_id".to_owned(), self.video_id.to_wire());
        Value::Object(o)
    }
}

/// Starts a multipart upload of a video file. The dashboard accepts the same body and applies
/// the same plan limits.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateUploadSession {
    /// The name of the video file on your device, at most 255 characters.
    pub file_name: String,
    /// The file's size in bytes, from 1 byte up to 100 GiB.
    pub file_size: i64,
    /// The file's MIME type.
    pub content_type: VideoMimeType,
    /// Optional. Lakeview accepts this number for compatibility and ignores it.
    /// A frame rate above your plan's limit does not prevent an upload.
    pub declared_frame_rate: Option<Option<f64>>,
    /// The length your client read from the file, in whole seconds. Optional. It refuses a
    /// file that is clearly over your Plan's limits before you upload it, and never approves a
    /// file. When your Team cannot go past its processing allowance, the upload holds back this
    /// length plus a tenth (at least 30 seconds) of processing, and a longer file fails
    /// processing. Zero counts as not sent.
    pub declared_duration_seconds: Option<Option<i64>>,
    /// The SHA-256 of the file, as 64 lowercase hex characters. Optional. The Video keeps it.
    pub content_hash: Option<Option<String>>,
    /// The Video whose Source this upload will replace. Only the change in size counts against the storage Quota.
    pub replace_video_id: Option<Option<String>>,
}

impl CreateUploadSession {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(file_name: impl Into<String>, file_size: i64, content_type: VideoMimeType) -> Self {
        Self {
            file_name: file_name.into(),
            file_size,
            content_type,
            declared_frame_rate: None,
            declared_duration_seconds: None,
            content_hash: None,
            replace_video_id: None,
        }
    }

    /// Sets `declared_frame_rate`. Pass `None` to send null.
    #[must_use]
    pub fn declared_frame_rate(mut self, value: Option<f64>) -> Self {
        self.declared_frame_rate = Some(value);
        self
    }

    /// Sets `declared_duration_seconds`. Pass `None` to send null.
    #[must_use]
    pub fn declared_duration_seconds(mut self, value: Option<i64>) -> Self {
        self.declared_duration_seconds = Some(value);
        self
    }

    /// Sets `content_hash`. Pass `None` to send null.
    #[must_use]
    pub fn content_hash(mut self, value: Option<String>) -> Self {
        self.content_hash = Some(value);
        self
    }

    /// Sets `replace_video_id`. Pass `None` to send null.
    #[must_use]
    pub fn replace_video_id(mut self, value: Option<String>) -> Self {
        self.replace_video_id = Some(value);
        self
    }
}

impl ToWire for CreateUploadSession {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("file_name".to_owned(), self.file_name.to_wire());
        o.insert("file_size".to_owned(), self.file_size.to_wire());
        o.insert("content_type".to_owned(), self.content_type.to_wire());
        if let Some(value) = &self.declared_frame_rate {
            o.insert("declared_frame_rate".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.declared_duration_seconds {
            o.insert("declared_duration_seconds".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.content_hash {
            o.insert("content_hash".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.replace_video_id {
            o.insert("replace_video_id".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Creates a Video from metadata alone, with no Source file yet. Only the API can do this; the
/// dashboard creates a Video when an upload starts.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateVideo {
    /// The Video's title, at most 255 characters.
    pub title: String,
    /// A longer description of the Video in Markdown, at most 5000 characters, or null for
    /// none.
    pub description: Option<Option<String>>,
    /// Up to 20 tags. Each tag may be at most 50 characters both as sent and after
    /// normalization. Optional.
    pub tags: Option<Vec<String>>,
    /// `orientation`
    pub orientation: Option<Option<VideoOrientation>>,
    /// The id of the field schema the Video's custom fields follow, from
    /// `GET /v1/field-schemas`. Leave it out to use your Team's default schema.
    pub field_schema_id: Option<String>,
    /// The Video's custom field values, by field key. Each value must fit its field in the
    /// schema: text for a text field, a number for a number field, true or false for a yes
    /// or no field, one of the choices for a choice field, and a list for a field that
    /// takes several values. A value that does not fit returns a 422 that names the field.
    /// Required when you send `field_schema_id`.
    pub custom_fields: Option<serde_json::Map<String, serde_json::Value>>,
}

impl CreateVideo {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            tags: None,
            orientation: None,
            field_schema_id: None,
            custom_fields: None,
        }
    }

    /// Sets `description`. Pass `None` to send null.
    #[must_use]
    pub fn description(mut self, value: Option<String>) -> Self {
        self.description = Some(value);
        self
    }

    /// Sets `tags`.
    #[must_use]
    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    /// Sets `orientation`. Pass `None` to send null.
    #[must_use]
    pub fn orientation(mut self, value: Option<VideoOrientation>) -> Self {
        self.orientation = Some(value);
        self
    }

    /// Sets `field_schema_id`.
    #[must_use]
    pub fn field_schema_id(mut self, value: impl Into<String>) -> Self {
        self.field_schema_id = Some(value.into());
        self
    }

    /// Sets `custom_fields`.
    #[must_use]
    pub fn custom_fields(mut self, value: serde_json::Map<String, serde_json::Value>) -> Self {
        self.custom_fields = Some(value);
        self
    }
}

impl ToWire for CreateVideo {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("title".to_owned(), self.title.to_wire());
        if let Some(value) = &self.description {
            o.insert("description".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.tags {
            o.insert("tags".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.orientation {
            o.insert("orientation".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.field_schema_id {
            o.insert("field_schema_id".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.custom_fields {
            o.insert("custom_fields".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// A link that lets anyone who has it watch one Video without signing in. `viewer_watermark` is
/// drawn over the player, so a leaked recording shows who the link was given to.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateWatchLink {
    /// A name for the Watch Link, to tell your links apart. At most 255 characters, or null for
    /// no name.
    pub label: Option<Option<String>>,
    /// Text drawn over the player for everyone who watches through this link, so a leaked
    /// recording shows who the link was given to. At most 255 characters, or null for no
    /// watermark.
    pub viewer_watermark: Option<Option<String>>,
    /// True lets anyone who has the link also save the Video's source file, with no login.
    /// Defaults to false, which is for watching only. It needs a paid plan, and a link with a
    /// `viewer_watermark` cannot have it.
    pub allows_download: Option<bool>,
    /// How long the link keeps opening, counted from now: `1h`, `24h`, `7d` or `30d`, or
    /// `none` for a link that never expires. It is a preset choice, not a date. On the Free
    /// plan only `1h` and `24h` are accepted.
    pub expiry: WatchLinkExpiry,
}

impl CreateWatchLink {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(expiry: WatchLinkExpiry) -> Self {
        Self { label: None, viewer_watermark: None, allows_download: None, expiry }
    }

    /// Sets `label`. Pass `None` to send null.
    #[must_use]
    pub fn label(mut self, value: Option<String>) -> Self {
        self.label = Some(value);
        self
    }

    /// Sets `viewer_watermark`. Pass `None` to send null.
    #[must_use]
    pub fn viewer_watermark(mut self, value: Option<String>) -> Self {
        self.viewer_watermark = Some(value);
        self
    }

    /// Sets `allows_download`.
    #[must_use]
    pub fn allows_download(mut self, value: bool) -> Self {
        self.allows_download = Some(value);
        self
    }
}

impl ToWire for CreateWatchLink {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.label {
            o.insert("label".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.viewer_watermark {
            o.insert("viewer_watermark".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.allows_download {
            o.insert("allows_download".to_owned(), value.to_wire());
        }
        o.insert("expiry".to_owned(), self.expiry.to_wire());
        Value::Object(o)
    }
}

/// A corrected caption file, in WebVTT or SubRip. The caption to correct is the one in the
/// URL, so its language and audio track stay the same and aren't in the body. The dashboard
/// accepts the same body.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct EditCaption {
    /// The new caption file, which replaces the current one. At most 5 MB, and it must be
    /// WebVTT (`.vtt`) or SubRip (`.srt`), judged by the file's extension, and hold at least
    /// one cue. An `.srt` file is converted to WebVTT.
    pub file: crate::FilePart,
}

impl EditCaption {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(file: crate::FilePart) -> Self {
        Self { file }
    }
}

impl EditCaption {
    pub(crate) fn to_form(&self) -> crate::http::Form {
        let mut form = crate::http::Form::new();
        form.file("file", &self.file);
        form
    }
}

/// A Video's whole chapter list, which replaces the one it has. An empty list removes the
/// chapters. The dashboard sends the same body.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct EditChapters {
    /// Every chapter of the Video, in time order. Each chapter ends where the next one
    /// starts, and the last one ends with the Video. Send an empty list to remove the
    /// chapters.
    pub chapters: Vec<EditChaptersChapter>,
}

impl EditChapters {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(chapters: Vec<EditChaptersChapter>) -> Self {
        Self { chapters }
    }
}

impl ToWire for EditChapters {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("chapters".to_owned(), self.chapters.to_wire());
        Value::Object(o)
    }
}

/// Edit chapters chapter.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct EditChaptersChapter {
    /// `start`
    pub start: f64,
    /// `title`
    pub title: String,
    /// `description`
    pub description: Option<Option<String>>,
}

impl EditChaptersChapter {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(start: f64, title: impl Into<String>) -> Self {
        Self { start, title: title.into(), description: None }
    }

    /// Sets `description`. Pass `None` to send null.
    #[must_use]
    pub fn description(mut self, value: Option<String>) -> Self {
        self.description = Some(value);
        self
    }
}

impl ToWire for EditChaptersChapter {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("start".to_owned(), self.start.to_wire());
        o.insert("title".to_owned(), self.title.to_wire());
        if let Some(value) = &self.description {
            o.insert("description".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Corrections to a Transcript's text: only the segments that change, and the version of the
/// Transcript they were made on. The dashboard sends the same body.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct EditTranscript {
    /// The `version` of the Transcript you read. When the Transcript has changed since,
    /// the corrections are refused, so they never land on text you did not see.
    pub version: i64,
    /// The corrected segments. Leave out the segments that stay as they are.
    pub segments: Vec<EditTranscriptSegment>,
}

impl EditTranscript {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(version: i64, segments: Vec<EditTranscriptSegment>) -> Self {
        Self { version, segments }
    }
}

impl ToWire for EditTranscript {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("version".to_owned(), self.version.to_wire());
        o.insert("segments".to_owned(), self.segments.to_wire());
        Value::Object(o)
    }
}

/// Edit transcript segment.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct EditTranscriptSegment {
    /// `id`
    pub id: String,
    /// `text`
    pub text: String,
}

impl EditTranscriptSegment {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(id: impl Into<String>, text: impl Into<String>) -> Self {
        Self { id: id.into(), text: text.into() }
    }
}

impl ToWire for EditTranscriptSegment {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("id".to_owned(), self.id.to_wire());
        o.insert("text".to_owned(), self.text.to_wire());
        Value::Object(o)
    }
}

/// Embed origin.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct EmbedOrigin {
    /// `origin`
    pub origin: String,
}

impl EmbedOrigin {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(origin: impl Into<String>) -> Self {
        Self { origin: origin.into() }
    }
}

impl ToWire for EmbedOrigin {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("origin".to_owned(), self.origin.to_wire());
        Value::Object(o)
    }
}

/// Completes an audio upload: the part number and ETag of each uploaded part, and the audio's
/// duration as your client read it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FinalizeAudioTrackUpload {
    /// Every part you uploaded, at least one: its `part_number`, counting from 1, and the
    /// `etag` the storage returned when the part was uploaded.
    pub parts: Vec<FinalizeAudioTrackUploadPart>,
    /// The audio's length in whole seconds, at least 1. It must be close to the Video's
    /// duration. The real length is checked again when the track is encoded.
    pub declared_duration_seconds: i64,
}

impl FinalizeAudioTrackUpload {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(parts: Vec<FinalizeAudioTrackUploadPart>, declared_duration_seconds: i64) -> Self {
        Self { parts, declared_duration_seconds }
    }
}

impl ToWire for FinalizeAudioTrackUpload {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("parts".to_owned(), self.parts.to_wire());
        o.insert("declared_duration_seconds".to_owned(), self.declared_duration_seconds.to_wire());
        Value::Object(o)
    }
}

/// Finalize audio track upload part.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FinalizeAudioTrackUploadPart {
    /// The part's number, counting from 1: the number it was uploaded with.
    pub part_number: i64,
    /// The `ETag` header from the response to that part's upload, quotes included.
    pub etag: String,
}

impl FinalizeAudioTrackUploadPart {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(part_number: i64, etag: impl Into<String>) -> Self {
        Self { part_number, etag: etag.into() }
    }
}

impl ToWire for FinalizeAudioTrackUploadPart {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("part_number".to_owned(), self.part_number.to_wire());
        o.insert("etag".to_owned(), self.etag.to_wire());
        Value::Object(o)
    }
}

/// Completes an upload: the part number and ETag of each uploaded part, the Folder to put the
/// Video in, and, optionally, what your client read from the file. The dashboard accepts the
/// same body.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FinalizeUploadSession {
    /// Every part you uploaded, at least one: its `part_number`, counting from 1, and the
    /// `etag` the storage returned when the part was uploaded.
    pub parts: Vec<FinalizeUploadSessionPart>,
    /// The Folder to put the Video in, which must be one of your Folders. Send null, or leave
    /// it out, to put the Video at the top level of your library.
    pub folder_id: Option<Option<String>>,
    /// What your client already knows about the file: `duration_seconds`,
    /// `resolution_width`, `resolution_height` and `probe_metadata`. Optional. It is saved on
    /// the new Video until Lakeview reads the file itself.
    pub source_metadata: Option<FinalizeUploadSessionSourceMetadata>,
}

impl FinalizeUploadSession {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(parts: Vec<FinalizeUploadSessionPart>) -> Self {
        Self { parts, folder_id: None, source_metadata: None }
    }

    /// Sets `folder_id`. Pass `None` to send null.
    #[must_use]
    pub fn folder_id(mut self, value: Option<String>) -> Self {
        self.folder_id = Some(value);
        self
    }

    /// Sets `source_metadata`.
    #[must_use]
    pub fn source_metadata(mut self, value: FinalizeUploadSessionSourceMetadata) -> Self {
        self.source_metadata = Some(value);
        self
    }
}

impl ToWire for FinalizeUploadSession {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("parts".to_owned(), self.parts.to_wire());
        if let Some(value) = &self.folder_id {
            o.insert("folder_id".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.source_metadata {
            o.insert("source_metadata".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Finalize upload session part.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FinalizeUploadSessionPart {
    /// The part's number, counting from 1: the number it was uploaded with.
    pub part_number: i64,
    /// The `ETag` header from the response to that part's upload, quotes included.
    pub etag: String,
}

impl FinalizeUploadSessionPart {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(part_number: i64, etag: impl Into<String>) -> Self {
        Self { part_number, etag: etag.into() }
    }
}

impl ToWire for FinalizeUploadSessionPart {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("part_number".to_owned(), self.part_number.to_wire());
        o.insert("etag".to_owned(), self.etag.to_wire());
        Value::Object(o)
    }
}

/// What your client already knows about the file: `duration_seconds`,
/// `resolution_width`, `resolution_height` and `probe_metadata`. Optional. It is saved on
/// the new Video until Lakeview reads the file itself.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FinalizeUploadSessionSourceMetadata {
    /// The length of the file in whole seconds, at least 1.
    pub duration_seconds: Option<Option<i64>>,
    /// The width of the video in pixels.
    pub resolution_width: Option<Option<i64>>,
    /// The height of the video in pixels.
    pub resolution_height: Option<Option<i64>>,
    /// The technical details your client read from the file, in the same shape as the Video's
    /// `probe_metadata`. When you send it, `video` and `audio_tracks` are required. Codec,
    /// container and colour names are not checked, so send the names your client reads.
    /// Lakeview replaces the whole object after it processes the file, using ffprobe's names.
    pub probe_metadata: Option<Option<FinalizeUploadSessionSourceMetadataProbeMetadata>>,
}

impl FinalizeUploadSessionSourceMetadata {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { duration_seconds: None, resolution_width: None, resolution_height: None, probe_metadata: None }
    }

    /// Sets `duration_seconds`. Pass `None` to send null.
    #[must_use]
    pub fn duration_seconds(mut self, value: Option<i64>) -> Self {
        self.duration_seconds = Some(value);
        self
    }

    /// Sets `resolution_width`. Pass `None` to send null.
    #[must_use]
    pub fn resolution_width(mut self, value: Option<i64>) -> Self {
        self.resolution_width = Some(value);
        self
    }

    /// Sets `resolution_height`. Pass `None` to send null.
    #[must_use]
    pub fn resolution_height(mut self, value: Option<i64>) -> Self {
        self.resolution_height = Some(value);
        self
    }

    /// Sets `probe_metadata`. Pass `None` to send null.
    #[must_use]
    pub fn probe_metadata(mut self, value: Option<FinalizeUploadSessionSourceMetadataProbeMetadata>) -> Self {
        self.probe_metadata = Some(value);
        self
    }
}

impl Default for FinalizeUploadSessionSourceMetadata {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for FinalizeUploadSessionSourceMetadata {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.duration_seconds {
            o.insert("duration_seconds".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.resolution_width {
            o.insert("resolution_width".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.resolution_height {
            o.insert("resolution_height".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.probe_metadata {
            o.insert("probe_metadata".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// The technical details your client read from the file, in the same shape as the Video's
/// `probe_metadata`. When you send it, `video` and `audio_tracks` are required. Codec,
/// container and colour names are not checked, so send the names your client reads.
/// Lakeview replaces the whole object after it processes the file, using ffprobe's names.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FinalizeUploadSessionSourceMetadataProbeMetadata {
    /// The first video stream of the file.
    pub video: Option<FinalizeUploadSessionSourceMetadataProbeMetadataVideo>,
    /// One entry per audio stream, in the order the file holds them. Send an empty list for a
    /// file with no audio.
    pub audio_tracks: Option<Vec<FinalizeUploadSessionSourceMetadataProbeMetadataAudioTrack>>,
    /// A short name for the file's container, such as `mp4` or `webm`.
    pub container: Option<Option<String>>,
    /// The bitrate of the whole file, in bits per second.
    pub bitrate: Option<Option<i64>>,
}

impl FinalizeUploadSessionSourceMetadataProbeMetadata {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { video: None, audio_tracks: None, container: None, bitrate: None }
    }

    /// Sets `video`.
    #[must_use]
    pub fn video(mut self, value: FinalizeUploadSessionSourceMetadataProbeMetadataVideo) -> Self {
        self.video = Some(value);
        self
    }

    /// Sets `audio_tracks`.
    #[must_use]
    pub fn audio_tracks(mut self, value: Vec<FinalizeUploadSessionSourceMetadataProbeMetadataAudioTrack>) -> Self {
        self.audio_tracks = Some(value);
        self
    }

    /// Sets `container`. Pass `None` to send null.
    #[must_use]
    pub fn container(mut self, value: Option<String>) -> Self {
        self.container = Some(value);
        self
    }

    /// Sets `bitrate`. Pass `None` to send null.
    #[must_use]
    pub fn bitrate(mut self, value: Option<i64>) -> Self {
        self.bitrate = Some(value);
        self
    }
}

impl Default for FinalizeUploadSessionSourceMetadataProbeMetadata {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for FinalizeUploadSessionSourceMetadataProbeMetadata {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.video {
            o.insert("video".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.audio_tracks {
            o.insert("audio_tracks".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.container {
            o.insert("container".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.bitrate {
            o.insert("bitrate".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Finalize upload session source metadata probe metadata audio track.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FinalizeUploadSessionSourceMetadataProbeMetadataAudioTrack {
    /// The track's position among the audio streams, as a decimal string: `0` for the first,
    /// `1` for the next. It counts audio streams only, so it is not ffprobe's stream index.
    /// No leading zero, at most 9 digits. Each key appears once in the list.
    pub key: String,
    /// The audio codec, such as `aac`, `ac3` or `opus`.
    pub codec: Option<Option<String>>,
    /// The number of channels: 1 for mono, 2 for stereo, 6 for 5.1.
    pub channels: Option<Option<i64>>,
    /// The sample rate in Hz.
    pub sample_rate: Option<Option<i64>>,
    /// True for the first audio stream only, false for every other one.
    pub primary: bool,
    /// The name of the track, such as `Director commentary`, from the stream's `title` tag.
    /// At most 255 characters.
    pub label: Option<Option<String>>,
    /// The language the file declares for the track, as an ISO 639 code such as `eng`.
    /// At most 255 characters.
    pub language: Option<Option<String>>,
}

impl FinalizeUploadSessionSourceMetadataProbeMetadataAudioTrack {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(key: impl Into<String>, primary: bool) -> Self {
        Self { key: key.into(), codec: None, channels: None, sample_rate: None, primary, label: None, language: None }
    }

    /// Sets `codec`. Pass `None` to send null.
    #[must_use]
    pub fn codec(mut self, value: Option<String>) -> Self {
        self.codec = Some(value);
        self
    }

    /// Sets `channels`. Pass `None` to send null.
    #[must_use]
    pub fn channels(mut self, value: Option<i64>) -> Self {
        self.channels = Some(value);
        self
    }

    /// Sets `sample_rate`. Pass `None` to send null.
    #[must_use]
    pub fn sample_rate(mut self, value: Option<i64>) -> Self {
        self.sample_rate = Some(value);
        self
    }

    /// Sets `label`. Pass `None` to send null.
    #[must_use]
    pub fn label(mut self, value: Option<String>) -> Self {
        self.label = Some(value);
        self
    }

    /// Sets `language`. Pass `None` to send null.
    #[must_use]
    pub fn language(mut self, value: Option<String>) -> Self {
        self.language = Some(value);
        self
    }
}

impl ToWire for FinalizeUploadSessionSourceMetadataProbeMetadataAudioTrack {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("key".to_owned(), self.key.to_wire());
        if let Some(value) = &self.codec {
            o.insert("codec".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.channels {
            o.insert("channels".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.sample_rate {
            o.insert("sample_rate".to_owned(), value.to_wire());
        }
        o.insert("primary".to_owned(), self.primary.to_wire());
        if let Some(value) = &self.label {
            o.insert("label".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.language {
            o.insert("language".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// The first video stream of the file.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FinalizeUploadSessionSourceMetadataProbeMetadataVideo {
    /// The video codec, such as `h264`, `hevc` or `vp9`.
    pub codec: Option<Option<String>>,
    /// The width of the video in pixels.
    pub width: Option<Option<i64>>,
    /// The height of the video in pixels.
    pub height: Option<Option<i64>>,
    /// The average frame rate in frames per second, as a number, not a fraction: send `29.97`,
    /// not `30000/1001`. It must be more than 0; send null when you could not measure it.
    pub frame_rate: Option<Option<f64>>,
    /// The bitrate of the video stream in bits per second. If your client can't tell the
    /// streams apart, send the bitrate of the whole file.
    pub bitrate: Option<Option<i64>>,
    /// The display aspect ratio as `width:height`, such as `16:9`.
    pub aspect_ratio: Option<Option<String>>,
    /// The clockwise rotation in degrees that shows the video upright, from 0 to 359, usually
    /// 0, 90, 180 or 270. Send 270, not -90.
    pub rotation: Option<i64>,
    /// The colour properties of the video stream. `full_range` is required.
    pub color: Option<FinalizeUploadSessionSourceMetadataProbeMetadataVideoColor>,
}

impl FinalizeUploadSessionSourceMetadataProbeMetadataVideo {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self {
            codec: None,
            width: None,
            height: None,
            frame_rate: None,
            bitrate: None,
            aspect_ratio: None,
            rotation: None,
            color: None,
        }
    }

    /// Sets `codec`. Pass `None` to send null.
    #[must_use]
    pub fn codec(mut self, value: Option<String>) -> Self {
        self.codec = Some(value);
        self
    }

    /// Sets `width`. Pass `None` to send null.
    #[must_use]
    pub fn width(mut self, value: Option<i64>) -> Self {
        self.width = Some(value);
        self
    }

    /// Sets `height`. Pass `None` to send null.
    #[must_use]
    pub fn height(mut self, value: Option<i64>) -> Self {
        self.height = Some(value);
        self
    }

    /// Sets `frame_rate`. Pass `None` to send null.
    #[must_use]
    pub fn frame_rate(mut self, value: Option<f64>) -> Self {
        self.frame_rate = Some(value);
        self
    }

    /// Sets `bitrate`. Pass `None` to send null.
    #[must_use]
    pub fn bitrate(mut self, value: Option<i64>) -> Self {
        self.bitrate = Some(value);
        self
    }

    /// Sets `aspect_ratio`. Pass `None` to send null.
    #[must_use]
    pub fn aspect_ratio(mut self, value: Option<String>) -> Self {
        self.aspect_ratio = Some(value);
        self
    }

    /// Sets `rotation`.
    #[must_use]
    pub fn rotation(mut self, value: i64) -> Self {
        self.rotation = Some(value);
        self
    }

    /// Sets `color`.
    #[must_use]
    pub fn color(mut self, value: FinalizeUploadSessionSourceMetadataProbeMetadataVideoColor) -> Self {
        self.color = Some(value);
        self
    }
}

impl Default for FinalizeUploadSessionSourceMetadataProbeMetadataVideo {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for FinalizeUploadSessionSourceMetadataProbeMetadataVideo {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.codec {
            o.insert("codec".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.width {
            o.insert("width".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.height {
            o.insert("height".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.frame_rate {
            o.insert("frame_rate".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.bitrate {
            o.insert("bitrate".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.aspect_ratio {
            o.insert("aspect_ratio".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.rotation {
            o.insert("rotation".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.color {
            o.insert("color".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// The colour properties of the video stream. `full_range` is required.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FinalizeUploadSessionSourceMetadataProbeMetadataVideoColor {
    /// The colour matrix, such as `bt709` or `bt2020nc`.
    pub space: Option<Option<String>>,
    /// The transfer function, such as `bt709`, or `smpte2084` or `arib-std-b67` for HDR video.
    pub transfer: Option<Option<String>>,
    /// The colour primaries, such as `bt709` or `bt2020`.
    pub primaries: Option<Option<String>>,
    /// True for full-range colour, false for limited (TV) range.
    pub full_range: Option<bool>,
}

impl FinalizeUploadSessionSourceMetadataProbeMetadataVideoColor {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { space: None, transfer: None, primaries: None, full_range: None }
    }

    /// Sets `space`. Pass `None` to send null.
    #[must_use]
    pub fn space(mut self, value: Option<String>) -> Self {
        self.space = Some(value);
        self
    }

    /// Sets `transfer`. Pass `None` to send null.
    #[must_use]
    pub fn transfer(mut self, value: Option<String>) -> Self {
        self.transfer = Some(value);
        self
    }

    /// Sets `primaries`. Pass `None` to send null.
    #[must_use]
    pub fn primaries(mut self, value: Option<String>) -> Self {
        self.primaries = Some(value);
        self
    }

    /// Sets `full_range`.
    #[must_use]
    pub fn full_range(mut self, value: bool) -> Self {
        self.full_range = Some(value);
        self
    }
}

impl Default for FinalizeUploadSessionSourceMetadataProbeMetadataVideoColor {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for FinalizeUploadSessionSourceMetadataProbeMetadataVideoColor {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.space {
            o.insert("space".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.transfer {
            o.insert("transfer".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.primaries {
            o.insert("primaries".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.full_range {
            o.insert("full_range".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// The Video that holds an ended Live Stream's recording, when the recording was uploaded instead
/// of made by Lakeview.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LinkLiveStreamRecording {
    /// The uploaded Video that holds the stream's recording, from the same team. The live
    /// viewing then counts under this Video: its Viewer Rows and the live part of its
    /// Video Totals, from the next nightly count. Only a stream without DVR takes one; with
    /// DVR Lakeview makes the recording itself. A stream keeps the first recording it was
    /// given, a Video is the recording of one stream only, and sending the same Video again
    /// changes nothing.
    pub video_id: String,
}

impl LinkLiveStreamRecording {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(video_id: impl Into<String>) -> Self {
        Self { video_id: video_id.into() }
    }
}

impl ToWire for LinkLiveStreamRecording {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("video_id".to_owned(), self.video_id.to_wire());
        Value::Object(o)
    }
}

/// Moves a Folder under another of your team's Folders, or to the top level when `parent_id` is
/// null. `parent_id` must be sent, so leaving it out by mistake can't move a Folder to the top.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MoveFolder {
    /// The Folder to move this one into, which must be one of your Folders. Send null to move
    /// it to the top level of the library. The field is required, even when it is null.
    pub parent_id: Option<String>,
}

impl MoveFolder {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(parent_id: Option<String>) -> Self {
        Self { parent_id }
    }
}

impl ToWire for MoveFolder {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("parent_id".to_owned(), self.parent_id.to_wire());
        Value::Object(o)
    }
}

/// Puts a Video in one of your team's Folders, or back at the top level when `folder_id` is null.
/// `folder_id` must be sent, so leaving it out by mistake can't take a Video out of its Folder.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MoveVideoToFolder {
    /// The Folder to file the Video in, which must be one of your Folders. Send null to move
    /// it to the top level of the library. The field is required, even when it is null.
    pub folder_id: Option<String>,
}

impl MoveVideoToFolder {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(folder_id: Option<String>) -> Self {
        Self { folder_id }
    }
}

impl ToWire for MoveVideoToFolder {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("folder_id".to_owned(), self.folder_id.to_wire());
        Value::Object(o)
    }
}

/// Renames a Folder. The name is stored in slug form and must not match
/// another Folder in the same place.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RenameFolder {
    /// The Folder's new name, at most 255 characters. It is stored in slug form, like a new
    /// Folder's name (`Customer stories` becomes `customer-stories`), and must not match another
    /// Folder in the same place. A name with nothing left after that is refused.
    pub name: String,
}

impl RenameFolder {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

impl ToWire for RenameFolder {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("name".to_owned(), self.name.to_wire());
        Value::Object(o)
    }
}

/// Renames a Tag. The name is stored in slug form and must not match another Tag of the Team.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RenameTag {
    /// The Tag's new name. It is stored in slug form (`Product demo` becomes
    /// `product-demo`). That form may be at most 50 characters, and must not match another
    /// Tag of your Team. A name with nothing left after that is refused.
    pub name: String,
}

impl RenameTag {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

impl ToWire for RenameTag {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("name".to_owned(), self.name.to_wire());
        Value::Object(o)
    }
}

/// Input for replacing a Video's Source. It names the Upload Session that holds the new file
/// and carries the same fields as finishing an upload (the parts with their ETags, plus
/// optional metadata the browser read). Replacing a Source means finishing that upload onto an
/// existing Video and processing it again.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ReplaceVideoSource {
    /// The Upload Session that holds the new file, which must be one of yours. Upload every
    /// part to it, then send it here instead of finalizing it.
    pub upload_session_id: String,
    /// Every part you uploaded, at least one: its `part_number`, counting from 1, and the
    /// `etag` the storage returned when the part was uploaded.
    pub parts: Vec<ReplaceVideoSourcePart>,
    /// What your client already knows about the new file: `duration_seconds`,
    /// `resolution_width`, `resolution_height` and `probe_metadata`. Optional, but leaving
    /// it out clears the Video's old values until Lakeview reads the new file itself. A
    /// Video processed by Engine needs `duration_seconds`: its replacement is refused
    /// without it.
    pub source_metadata: Option<ReplaceVideoSourceSourceMetadata>,
}

impl ReplaceVideoSource {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(upload_session_id: impl Into<String>, parts: Vec<ReplaceVideoSourcePart>) -> Self {
        Self { upload_session_id: upload_session_id.into(), parts, source_metadata: None }
    }

    /// Sets `source_metadata`.
    #[must_use]
    pub fn source_metadata(mut self, value: ReplaceVideoSourceSourceMetadata) -> Self {
        self.source_metadata = Some(value);
        self
    }
}

impl ToWire for ReplaceVideoSource {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("upload_session_id".to_owned(), self.upload_session_id.to_wire());
        o.insert("parts".to_owned(), self.parts.to_wire());
        if let Some(value) = &self.source_metadata {
            o.insert("source_metadata".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Replace video source part.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ReplaceVideoSourcePart {
    /// The part's number, counting from 1: the number it was uploaded with.
    pub part_number: i64,
    /// The `ETag` header from the response to that part's upload, quotes included.
    pub etag: String,
}

impl ReplaceVideoSourcePart {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(part_number: i64, etag: impl Into<String>) -> Self {
        Self { part_number, etag: etag.into() }
    }
}

impl ToWire for ReplaceVideoSourcePart {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("part_number".to_owned(), self.part_number.to_wire());
        o.insert("etag".to_owned(), self.etag.to_wire());
        Value::Object(o)
    }
}

/// What your client already knows about the new file: `duration_seconds`,
/// `resolution_width`, `resolution_height` and `probe_metadata`. Optional, but leaving
/// it out clears the Video's old values until Lakeview reads the new file itself. A
/// Video processed by Engine needs `duration_seconds`: its replacement is refused
/// without it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ReplaceVideoSourceSourceMetadata {
    /// The length of the file in whole seconds, at least 1.
    pub duration_seconds: Option<Option<i64>>,
    /// The width of the video in pixels.
    pub resolution_width: Option<Option<i64>>,
    /// The height of the video in pixels.
    pub resolution_height: Option<Option<i64>>,
    /// The technical details your client read from the file, in the same shape as the Video's
    /// `probe_metadata`. When you send it, `video` and `audio_tracks` are required. Codec,
    /// container and colour names are not checked, so send the names your client reads.
    /// Lakeview replaces the whole object after it processes the file, using ffprobe's names.
    pub probe_metadata: Option<Option<ReplaceVideoSourceSourceMetadataProbeMetadata>>,
}

impl ReplaceVideoSourceSourceMetadata {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { duration_seconds: None, resolution_width: None, resolution_height: None, probe_metadata: None }
    }

    /// Sets `duration_seconds`. Pass `None` to send null.
    #[must_use]
    pub fn duration_seconds(mut self, value: Option<i64>) -> Self {
        self.duration_seconds = Some(value);
        self
    }

    /// Sets `resolution_width`. Pass `None` to send null.
    #[must_use]
    pub fn resolution_width(mut self, value: Option<i64>) -> Self {
        self.resolution_width = Some(value);
        self
    }

    /// Sets `resolution_height`. Pass `None` to send null.
    #[must_use]
    pub fn resolution_height(mut self, value: Option<i64>) -> Self {
        self.resolution_height = Some(value);
        self
    }

    /// Sets `probe_metadata`. Pass `None` to send null.
    #[must_use]
    pub fn probe_metadata(mut self, value: Option<ReplaceVideoSourceSourceMetadataProbeMetadata>) -> Self {
        self.probe_metadata = Some(value);
        self
    }
}

impl Default for ReplaceVideoSourceSourceMetadata {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for ReplaceVideoSourceSourceMetadata {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.duration_seconds {
            o.insert("duration_seconds".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.resolution_width {
            o.insert("resolution_width".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.resolution_height {
            o.insert("resolution_height".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.probe_metadata {
            o.insert("probe_metadata".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// The technical details your client read from the file, in the same shape as the Video's
/// `probe_metadata`. When you send it, `video` and `audio_tracks` are required. Codec,
/// container and colour names are not checked, so send the names your client reads.
/// Lakeview replaces the whole object after it processes the file, using ffprobe's names.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ReplaceVideoSourceSourceMetadataProbeMetadata {
    /// The first video stream of the file.
    pub video: Option<ReplaceVideoSourceSourceMetadataProbeMetadataVideo>,
    /// One entry per audio stream, in the order the file holds them. Send an empty list for a
    /// file with no audio.
    pub audio_tracks: Option<Vec<ReplaceVideoSourceSourceMetadataProbeMetadataAudioTrack>>,
    /// A short name for the file's container, such as `mp4` or `webm`.
    pub container: Option<Option<String>>,
    /// The bitrate of the whole file, in bits per second.
    pub bitrate: Option<Option<i64>>,
}

impl ReplaceVideoSourceSourceMetadataProbeMetadata {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { video: None, audio_tracks: None, container: None, bitrate: None }
    }

    /// Sets `video`.
    #[must_use]
    pub fn video(mut self, value: ReplaceVideoSourceSourceMetadataProbeMetadataVideo) -> Self {
        self.video = Some(value);
        self
    }

    /// Sets `audio_tracks`.
    #[must_use]
    pub fn audio_tracks(mut self, value: Vec<ReplaceVideoSourceSourceMetadataProbeMetadataAudioTrack>) -> Self {
        self.audio_tracks = Some(value);
        self
    }

    /// Sets `container`. Pass `None` to send null.
    #[must_use]
    pub fn container(mut self, value: Option<String>) -> Self {
        self.container = Some(value);
        self
    }

    /// Sets `bitrate`. Pass `None` to send null.
    #[must_use]
    pub fn bitrate(mut self, value: Option<i64>) -> Self {
        self.bitrate = Some(value);
        self
    }
}

impl Default for ReplaceVideoSourceSourceMetadataProbeMetadata {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for ReplaceVideoSourceSourceMetadataProbeMetadata {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.video {
            o.insert("video".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.audio_tracks {
            o.insert("audio_tracks".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.container {
            o.insert("container".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.bitrate {
            o.insert("bitrate".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Replace video source source metadata probe metadata audio track.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ReplaceVideoSourceSourceMetadataProbeMetadataAudioTrack {
    /// The track's position among the audio streams, as a decimal string: `0` for the first,
    /// `1` for the next. It counts audio streams only, so it is not ffprobe's stream index.
    /// No leading zero, at most 9 digits. Each key appears once in the list.
    pub key: String,
    /// The audio codec, such as `aac`, `ac3` or `opus`.
    pub codec: Option<Option<String>>,
    /// The number of channels: 1 for mono, 2 for stereo, 6 for 5.1.
    pub channels: Option<Option<i64>>,
    /// The sample rate in Hz.
    pub sample_rate: Option<Option<i64>>,
    /// True for the first audio stream only, false for every other one.
    pub primary: bool,
    /// The name of the track, such as `Director commentary`, from the stream's `title` tag.
    /// At most 255 characters.
    pub label: Option<Option<String>>,
    /// The language the file declares for the track, as an ISO 639 code such as `eng`.
    /// At most 255 characters.
    pub language: Option<Option<String>>,
}

impl ReplaceVideoSourceSourceMetadataProbeMetadataAudioTrack {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(key: impl Into<String>, primary: bool) -> Self {
        Self { key: key.into(), codec: None, channels: None, sample_rate: None, primary, label: None, language: None }
    }

    /// Sets `codec`. Pass `None` to send null.
    #[must_use]
    pub fn codec(mut self, value: Option<String>) -> Self {
        self.codec = Some(value);
        self
    }

    /// Sets `channels`. Pass `None` to send null.
    #[must_use]
    pub fn channels(mut self, value: Option<i64>) -> Self {
        self.channels = Some(value);
        self
    }

    /// Sets `sample_rate`. Pass `None` to send null.
    #[must_use]
    pub fn sample_rate(mut self, value: Option<i64>) -> Self {
        self.sample_rate = Some(value);
        self
    }

    /// Sets `label`. Pass `None` to send null.
    #[must_use]
    pub fn label(mut self, value: Option<String>) -> Self {
        self.label = Some(value);
        self
    }

    /// Sets `language`. Pass `None` to send null.
    #[must_use]
    pub fn language(mut self, value: Option<String>) -> Self {
        self.language = Some(value);
        self
    }
}

impl ToWire for ReplaceVideoSourceSourceMetadataProbeMetadataAudioTrack {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("key".to_owned(), self.key.to_wire());
        if let Some(value) = &self.codec {
            o.insert("codec".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.channels {
            o.insert("channels".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.sample_rate {
            o.insert("sample_rate".to_owned(), value.to_wire());
        }
        o.insert("primary".to_owned(), self.primary.to_wire());
        if let Some(value) = &self.label {
            o.insert("label".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.language {
            o.insert("language".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// The first video stream of the file.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ReplaceVideoSourceSourceMetadataProbeMetadataVideo {
    /// The video codec, such as `h264`, `hevc` or `vp9`.
    pub codec: Option<Option<String>>,
    /// The width of the video in pixels.
    pub width: Option<Option<i64>>,
    /// The height of the video in pixels.
    pub height: Option<Option<i64>>,
    /// The average frame rate in frames per second, as a number, not a fraction: send `29.97`,
    /// not `30000/1001`. It must be more than 0; send null when you could not measure it.
    pub frame_rate: Option<Option<f64>>,
    /// The bitrate of the video stream in bits per second. If your client can't tell the
    /// streams apart, send the bitrate of the whole file.
    pub bitrate: Option<Option<i64>>,
    /// The display aspect ratio as `width:height`, such as `16:9`.
    pub aspect_ratio: Option<Option<String>>,
    /// The clockwise rotation in degrees that shows the video upright, from 0 to 359, usually
    /// 0, 90, 180 or 270. Send 270, not -90.
    pub rotation: Option<i64>,
    /// The colour properties of the video stream. `full_range` is required.
    pub color: Option<ReplaceVideoSourceSourceMetadataProbeMetadataVideoColor>,
}

impl ReplaceVideoSourceSourceMetadataProbeMetadataVideo {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self {
            codec: None,
            width: None,
            height: None,
            frame_rate: None,
            bitrate: None,
            aspect_ratio: None,
            rotation: None,
            color: None,
        }
    }

    /// Sets `codec`. Pass `None` to send null.
    #[must_use]
    pub fn codec(mut self, value: Option<String>) -> Self {
        self.codec = Some(value);
        self
    }

    /// Sets `width`. Pass `None` to send null.
    #[must_use]
    pub fn width(mut self, value: Option<i64>) -> Self {
        self.width = Some(value);
        self
    }

    /// Sets `height`. Pass `None` to send null.
    #[must_use]
    pub fn height(mut self, value: Option<i64>) -> Self {
        self.height = Some(value);
        self
    }

    /// Sets `frame_rate`. Pass `None` to send null.
    #[must_use]
    pub fn frame_rate(mut self, value: Option<f64>) -> Self {
        self.frame_rate = Some(value);
        self
    }

    /// Sets `bitrate`. Pass `None` to send null.
    #[must_use]
    pub fn bitrate(mut self, value: Option<i64>) -> Self {
        self.bitrate = Some(value);
        self
    }

    /// Sets `aspect_ratio`. Pass `None` to send null.
    #[must_use]
    pub fn aspect_ratio(mut self, value: Option<String>) -> Self {
        self.aspect_ratio = Some(value);
        self
    }

    /// Sets `rotation`.
    #[must_use]
    pub fn rotation(mut self, value: i64) -> Self {
        self.rotation = Some(value);
        self
    }

    /// Sets `color`.
    #[must_use]
    pub fn color(mut self, value: ReplaceVideoSourceSourceMetadataProbeMetadataVideoColor) -> Self {
        self.color = Some(value);
        self
    }
}

impl Default for ReplaceVideoSourceSourceMetadataProbeMetadataVideo {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for ReplaceVideoSourceSourceMetadataProbeMetadataVideo {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.codec {
            o.insert("codec".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.width {
            o.insert("width".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.height {
            o.insert("height".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.frame_rate {
            o.insert("frame_rate".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.bitrate {
            o.insert("bitrate".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.aspect_ratio {
            o.insert("aspect_ratio".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.rotation {
            o.insert("rotation".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.color {
            o.insert("color".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// The colour properties of the video stream. `full_range` is required.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ReplaceVideoSourceSourceMetadataProbeMetadataVideoColor {
    /// The colour matrix, such as `bt709` or `bt2020nc`.
    pub space: Option<Option<String>>,
    /// The transfer function, such as `bt709`, or `smpte2084` or `arib-std-b67` for HDR video.
    pub transfer: Option<Option<String>>,
    /// The colour primaries, such as `bt709` or `bt2020`.
    pub primaries: Option<Option<String>>,
    /// True for full-range colour, false for limited (TV) range.
    pub full_range: Option<bool>,
}

impl ReplaceVideoSourceSourceMetadataProbeMetadataVideoColor {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { space: None, transfer: None, primaries: None, full_range: None }
    }

    /// Sets `space`. Pass `None` to send null.
    #[must_use]
    pub fn space(mut self, value: Option<String>) -> Self {
        self.space = Some(value);
        self
    }

    /// Sets `transfer`. Pass `None` to send null.
    #[must_use]
    pub fn transfer(mut self, value: Option<String>) -> Self {
        self.transfer = Some(value);
        self
    }

    /// Sets `primaries`. Pass `None` to send null.
    #[must_use]
    pub fn primaries(mut self, value: Option<String>) -> Self {
        self.primaries = Some(value);
        self
    }

    /// Sets `full_range`.
    #[must_use]
    pub fn full_range(mut self, value: bool) -> Self {
        self.full_range = Some(value);
        self
    }
}

impl Default for ReplaceVideoSourceSourceMetadataProbeMetadataVideoColor {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for ReplaceVideoSourceSourceMetadataProbeMetadataVideoColor {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.space {
            o.insert("space".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.transfer {
            o.insert("transfer".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.primaries {
            o.insert("primaries".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.full_range {
            o.insert("full_range".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Asks for caption translations: the languages to translate into, and optionally the audio
/// track whose captions to translate. Without `audio_track_id`, the Video's primary track is
/// used; every Video has one. With `retranslate`, a language that already has a caption is
/// translated again. Add `force` to also replace a translation someone has edited. A caption a
/// person uploaded is never replaced. The dashboard accepts the same body.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RequestCaptionTranslation {
    /// The languages to translate the captions into: 1 to 25 BCP-47 style tags, such as `en`
    /// or `pt-BR`, each listed once. A language that matches the source track's language is
    /// skipped.
    pub target_languages: Vec<String>,
    /// The Audio Track whose transcript is translated. Leave it out, or send null, to use the
    /// Video's primary track. A track without a ready transcript returns a 422.
    pub audio_track_id: Option<Option<String>>,
    /// Whether to translate again a language that already has a caption, which is charged
    /// again. Defaults to false, which skips that language.
    pub retranslate: Option<bool>,
    /// Whether to overwrite a translation a person has edited. Defaults to false, which skips
    /// it. A caption a person uploaded is never overwritten.
    pub force: Option<bool>,
}

impl RequestCaptionTranslation {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(target_languages: Vec<String>) -> Self {
        Self { target_languages, audio_track_id: None, retranslate: None, force: None }
    }

    /// Sets `audio_track_id`. Pass `None` to send null.
    #[must_use]
    pub fn audio_track_id(mut self, value: Option<String>) -> Self {
        self.audio_track_id = Some(value);
        self
    }

    /// Sets `retranslate`.
    #[must_use]
    pub fn retranslate(mut self, value: bool) -> Self {
        self.retranslate = Some(value);
        self
    }

    /// Sets `force`.
    #[must_use]
    pub fn force(mut self, value: bool) -> Self {
        self.force = Some(value);
        self
    }
}

impl ToWire for RequestCaptionTranslation {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("target_languages".to_owned(), self.target_languages.to_wire());
        if let Some(value) = &self.audio_track_id {
            o.insert("audio_track_id".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.retranslate {
            o.insert("retranslate".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.force {
            o.insert("force".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Reschedule live event.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RescheduleLiveEvent {
    /// The new start, in the future, as an ISO 8601 time.
    pub scheduled_start_at: String,
    /// How long you plan the event to last, in minutes, up to the longest your plan allows.
    /// Omit to keep the length, or send null for the default of 60. The new length also
    /// moves the time the event is cut off, 2 hours after its planned end. When the length
    /// changes, each registrant gets an email that updates their calendar entry.
    pub planned_minutes: Option<Option<i64>>,
    /// The time zone the event's page shows its times in. The event keeps its own when left out.
    pub timezone: Option<String>,
    /// Omit to keep the estimate or send null to clear it. Available for meetings and unopened Studio events.
    pub expected_viewers: Option<Option<i64>>,
}

impl RescheduleLiveEvent {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(scheduled_start_at: impl Into<String>) -> Self {
        Self {
            scheduled_start_at: scheduled_start_at.into(),
            planned_minutes: None,
            timezone: None,
            expected_viewers: None,
        }
    }

    /// Sets `planned_minutes`. Pass `None` to send null.
    #[must_use]
    pub fn planned_minutes(mut self, value: Option<i64>) -> Self {
        self.planned_minutes = Some(value);
        self
    }

    /// Sets `timezone`.
    #[must_use]
    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = Some(value.into());
        self
    }

    /// Sets `expected_viewers`. Pass `None` to send null.
    #[must_use]
    pub fn expected_viewers(mut self, value: Option<i64>) -> Self {
        self.expected_viewers = Some(value);
        self
    }
}

impl ToWire for RescheduleLiveEvent {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("scheduled_start_at".to_owned(), self.scheduled_start_at.to_wire());
        if let Some(value) = &self.planned_minutes {
            o.insert("planned_minutes".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.timezone {
            o.insert("timezone".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.expected_viewers {
            o.insert("expected_viewers".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Reserves a live stream that you send from your own encoder. The stream belongs to the
/// User making the call. `latency_tier` can only be `normal` here: `realtime` is for meeting streams
/// and Studio streams, which Lakeview starts itself.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ReserveLiveStream {
    /// The stream's name, shown on its watch page. At most 255 characters.
    pub title: String,
    /// Whether the stream is kept as a Video when it ends. Defaults to true. With it off, no
    /// Video is made.
    pub dvr_mode: Option<bool>,
    /// What sends the feed. `encoder`, the default, is your own encoder. `studio` is refused:
    /// Studio streams start from the Studio, not through the API.
    pub source: Option<LiveStreamReserveSource>,
    /// How far behind the source viewers are. `normal`, the default, is HLS, about 20 seconds
    /// behind, and the only tier your own encoder may use. `realtime` is only for
    /// meeting and Studio streams. Its viewers are about 22 seconds behind.
    pub latency_tier: Option<String>,
    /// The id of the field schema the Live Stream's custom fields follow, from
    /// `GET /v1/field-schemas`. Leave it out to use your Team's default schema.
    pub field_schema_id: Option<String>,
    /// The Live Stream's custom field values, by field key. Each value must fit its field in
    /// the schema: text for a text field, a number for a number field, true or false for a
    /// yes or no field, one of the choices for a choice field, and a list for a field that
    /// takes several values. A value that does not fit returns a 422 that names the field.
    /// Required when you send `field_schema_id`.
    pub custom_fields: Option<serde_json::Map<String, serde_json::Value>>,
    /// When you plan to start, shown to viewers as a countdown on the watch page. It must be
    /// in the future. It is a promise to your viewers, not a trigger: the stream still goes
    /// live when you press Go Live, earlier or later.
    pub scheduled_start_at: Option<Option<String>>,
    /// How long you plan to stream, in minutes, from `scheduled_start_at`. A booking holds
    /// room on a live server for this long and 2 hours more, and moving or lengthening it checks that room
    /// again. Defaults to 60, and can be no longer than the longest recording your plan
    /// keeps. A stream still live after those 2 hours, or after that longest
    /// recording, is cut off.
    pub planned_minutes: Option<Option<i64>>,
}

impl ReserveLiveStream {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            dvr_mode: None,
            source: None,
            latency_tier: None,
            field_schema_id: None,
            custom_fields: None,
            scheduled_start_at: None,
            planned_minutes: None,
        }
    }

    /// Sets `dvr_mode`.
    #[must_use]
    pub fn dvr_mode(mut self, value: bool) -> Self {
        self.dvr_mode = Some(value);
        self
    }

    /// Sets `source`.
    #[must_use]
    pub fn source(mut self, value: LiveStreamReserveSource) -> Self {
        self.source = Some(value);
        self
    }

    /// Sets `latency_tier`.
    #[must_use]
    pub fn latency_tier(mut self, value: impl Into<String>) -> Self {
        self.latency_tier = Some(value.into());
        self
    }

    /// Sets `field_schema_id`.
    #[must_use]
    pub fn field_schema_id(mut self, value: impl Into<String>) -> Self {
        self.field_schema_id = Some(value.into());
        self
    }

    /// Sets `custom_fields`.
    #[must_use]
    pub fn custom_fields(mut self, value: serde_json::Map<String, serde_json::Value>) -> Self {
        self.custom_fields = Some(value);
        self
    }

    /// Sets `scheduled_start_at`. Pass `None` to send null.
    #[must_use]
    pub fn scheduled_start_at(mut self, value: Option<String>) -> Self {
        self.scheduled_start_at = Some(value);
        self
    }

    /// Sets `planned_minutes`. Pass `None` to send null.
    #[must_use]
    pub fn planned_minutes(mut self, value: Option<i64>) -> Self {
        self.planned_minutes = Some(value);
        self
    }
}

impl ToWire for ReserveLiveStream {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("title".to_owned(), self.title.to_wire());
        if let Some(value) = &self.dvr_mode {
            o.insert("dvr_mode".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.source {
            o.insert("source".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.latency_tier {
            o.insert("latency_tier".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.field_schema_id {
            o.insert("field_schema_id".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.custom_fields {
            o.insert("custom_fields".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.scheduled_start_at {
            o.insert("scheduled_start_at".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.planned_minutes {
            o.insert("planned_minutes".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Re-transcribe, from the app and the API. The language is checked here because the provider
/// rejects a hint it does not take, and by then the old transcript is gone.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Retranscribe {
    /// The spoken language, as a tag such as `sq`. Leave it out to let the provider detect it.
    pub language: Option<Option<RetranscribeLanguage>>,
}

impl Retranscribe {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { language: None }
    }

    /// Sets `language`. Pass `None` to send null.
    #[must_use]
    pub fn language(mut self, value: Option<RetranscribeLanguage>) -> Self {
        self.language = Some(value);
        self
    }
}

impl Default for Retranscribe {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for Retranscribe {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.language {
            o.insert("language".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Store live event.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StoreLiveEvent {
    /// How the event goes live: `encoder` for your own encoder (such as OBS), `meeting` for a
    /// meeting the Meeting Bot joins, `studio` for the Studio in the browser, or `video` for
    /// a ready Video played at the start time.
    pub source: BroadcastSource,
    /// Expected concurrent viewers for a meeting or Studio event, up to your Team's realtime limit.
    pub expected_viewers: Option<Option<i64>>,
    /// The event's name, shown on its page.
    pub title: String,
    /// When the event starts, in the future, as an ISO 8601 time.
    pub scheduled_start_at: String,
    /// How long you plan the event to last, in minutes, up to the longest your plan allows.
    /// 60 when left out. It sets the end of the entry in your registrants' calendars. An
    /// `encoder`, `meeting` or `studio` event can run up to 2 hours past its planned end,
    /// and is then cut off. A `video` event ends when its Video does.
    pub planned_minutes: Option<Option<i64>>,
    /// The time zone the event's page shows its times in. UTC when left out.
    pub timezone: Option<String>,
    /// For a `meeting` event: the meeting link the Meeting Bot joins.
    pub meeting_url: Option<crate::Secret>,
    /// For a `meeting` event: `speaker` shows whoever talks, `gallery` shows everyone. `speaker`
    /// when left out.
    pub layout: Option<MeetingLayout>,
    /// For a `meeting` event: where a shared screen goes, `overlap`, `beside` or `hide`.
    pub screen_share: Option<ScreenShareLayout>,
    /// For a `meeting` event: whether the meeting is held in English. True when left out.
    pub in_english: Option<bool>,
    /// For a `meeting` event: confirms that the people in the call are told that it is
    /// recorded and shown live. Lakeview keeps who confirmed it and when, and the bot also
    /// writes it in the call's chat when it joins. Send `true` once you have told them, or
    /// will before the call. `false` returns a 422. A booking without this field still
    /// works and counts as not confirmed.
    pub participants_told: Option<bool>,
    /// For an `encoder` event: whether the stream lands in your library as a Video when it ends.
    /// True when left out.
    pub keep_recording: Option<bool>,
    /// For a `video` event: the ready Video played at the start time.
    pub video_id: Option<String>,
    /// For a `video` event: the label that tells viewers it was recorded earlier.
    pub prerecorded_label: Option<String>,
    /// The values of your Team's custom fields, by field key, checked against the Team's
    /// default field schema as the app's form checks them. A field the schema marks
    /// required must be given. Not for a `video` event.
    pub custom_fields: Option<serde_json::Map<String, serde_json::Value>>,
}

impl StoreLiveEvent {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(source: BroadcastSource, title: impl Into<String>, scheduled_start_at: impl Into<String>) -> Self {
        Self {
            source,
            expected_viewers: None,
            title: title.into(),
            scheduled_start_at: scheduled_start_at.into(),
            planned_minutes: None,
            timezone: None,
            meeting_url: None,
            layout: None,
            screen_share: None,
            in_english: None,
            participants_told: None,
            keep_recording: None,
            video_id: None,
            prerecorded_label: None,
            custom_fields: None,
        }
    }

    /// Sets `expected_viewers`. Pass `None` to send null.
    #[must_use]
    pub fn expected_viewers(mut self, value: Option<i64>) -> Self {
        self.expected_viewers = Some(value);
        self
    }

    /// Sets `planned_minutes`. Pass `None` to send null.
    #[must_use]
    pub fn planned_minutes(mut self, value: Option<i64>) -> Self {
        self.planned_minutes = Some(value);
        self
    }

    /// Sets `timezone`.
    #[must_use]
    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = Some(value.into());
        self
    }

    /// Sets `meeting_url`.
    #[must_use]
    pub fn meeting_url(mut self, value: crate::Secret) -> Self {
        self.meeting_url = Some(value);
        self
    }

    /// Sets `layout`.
    #[must_use]
    pub fn layout(mut self, value: MeetingLayout) -> Self {
        self.layout = Some(value);
        self
    }

    /// Sets `screen_share`.
    #[must_use]
    pub fn screen_share(mut self, value: ScreenShareLayout) -> Self {
        self.screen_share = Some(value);
        self
    }

    /// Sets `in_english`.
    #[must_use]
    pub fn in_english(mut self, value: bool) -> Self {
        self.in_english = Some(value);
        self
    }

    /// Sets `participants_told`.
    #[must_use]
    pub fn participants_told(mut self, value: bool) -> Self {
        self.participants_told = Some(value);
        self
    }

    /// Sets `keep_recording`.
    #[must_use]
    pub fn keep_recording(mut self, value: bool) -> Self {
        self.keep_recording = Some(value);
        self
    }

    /// Sets `video_id`.
    #[must_use]
    pub fn video_id(mut self, value: impl Into<String>) -> Self {
        self.video_id = Some(value.into());
        self
    }

    /// Sets `prerecorded_label`.
    #[must_use]
    pub fn prerecorded_label(mut self, value: impl Into<String>) -> Self {
        self.prerecorded_label = Some(value.into());
        self
    }

    /// Sets `custom_fields`.
    #[must_use]
    pub fn custom_fields(mut self, value: serde_json::Map<String, serde_json::Value>) -> Self {
        self.custom_fields = Some(value);
        self
    }
}

impl ToWire for StoreLiveEvent {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("source".to_owned(), self.source.to_wire());
        if let Some(value) = &self.expected_viewers {
            o.insert("expected_viewers".to_owned(), value.to_wire());
        }
        o.insert("title".to_owned(), self.title.to_wire());
        o.insert("scheduled_start_at".to_owned(), self.scheduled_start_at.to_wire());
        if let Some(value) = &self.planned_minutes {
            o.insert("planned_minutes".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.timezone {
            o.insert("timezone".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.meeting_url {
            o.insert("meeting_url".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.layout {
            o.insert("layout".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.screen_share {
            o.insert("screen_share".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.in_english {
            o.insert("in_english".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.participants_told {
            o.insert("participants_told".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.keep_recording {
            o.insert("keep_recording".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.video_id {
            o.insert("video_id".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.prerecorded_label {
            o.insert("prerecorded_label".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.custom_fields {
            o.insert("custom_fields".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Team update overage budget cents.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TeamUpdateOverageBudgetCents {
    /// The monthly overage limit in whole cents, from 1 to 10000000.
    /// Send null, or leave it out, to remove the limit.
    pub budget_cents: Option<Option<i64>>,
}

impl TeamUpdateOverageBudgetCents {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { budget_cents: None }
    }

    /// Sets `budget_cents`. Pass `None` to send null.
    #[must_use]
    pub fn budget_cents(mut self, value: Option<i64>) -> Self {
        self.budget_cents = Some(value);
        self
    }
}

impl Default for TeamUpdateOverageBudgetCents {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for TeamUpdateOverageBudgetCents {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.budget_cents {
            o.insert("budget_cents".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Update live event.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UpdateLiveEvent {
    /// The event's name, shown on its page, in its emails and on its replay. Registrants are
    /// not told of a new one.
    pub title: Option<String>,
    /// What the event is about, shown on its page. Null clears it.
    pub description: Option<Option<String>>,
    /// `open` lets anyone watch, `form` asks people to sign up with a form first, `sso` asks
    /// them to sign in with one of your Team's SSO connections. Once someone has registered,
    /// how they register can no longer change.
    pub registration_mode: Option<UpdateLiveEventRegistrationMode>,
    /// How many people can register, or null for no limit. Once that many are registered, the
    /// sign-up page says that all places are taken, and adding a registration is a 409. A
    /// place comes free when somebody cancels or you remove a registration. A limit below
    /// the number already registered removes nobody. Sent on its own, it can be changed in
    /// every state.
    pub registration_limit: Option<Option<i64>>,
    /// For `sso`: the codes of the SSO connections people may sign in with.
    pub sso_connections: Option<Vec<String>>,
    /// The room's features to switch on or off: `chat`, `qa`, `polls`, `reactions`, `cta`
    /// (the call to action) and `qa_hold` (new questions wait for your approval). Features
    /// left out keep their setting.
    pub room_features: Option<UpdateLiveEventRoomFeatures>,
    /// The values of your Team's custom fields, by field key, checked against the Team's
    /// default field schema as the app's form checks them. Send them all: they replace the
    /// stored values, and a field the schema marks required must be given. Left out, the
    /// stored values stay.
    pub custom_fields: Option<serde_json::Map<String, serde_json::Value>>,
}

impl UpdateLiveEvent {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            registration_mode: None,
            registration_limit: None,
            sso_connections: None,
            room_features: None,
            custom_fields: None,
        }
    }

    /// Sets `title`.
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Sets `description`. Pass `None` to send null.
    #[must_use]
    pub fn description(mut self, value: Option<String>) -> Self {
        self.description = Some(value);
        self
    }

    /// Sets `registration_mode`.
    #[must_use]
    pub fn registration_mode(mut self, value: UpdateLiveEventRegistrationMode) -> Self {
        self.registration_mode = Some(value);
        self
    }

    /// Sets `registration_limit`. Pass `None` to send null.
    #[must_use]
    pub fn registration_limit(mut self, value: Option<i64>) -> Self {
        self.registration_limit = Some(value);
        self
    }

    /// Sets `sso_connections`.
    #[must_use]
    pub fn sso_connections(mut self, value: Vec<String>) -> Self {
        self.sso_connections = Some(value);
        self
    }

    /// Sets `room_features`.
    #[must_use]
    pub fn room_features(mut self, value: UpdateLiveEventRoomFeatures) -> Self {
        self.room_features = Some(value);
        self
    }

    /// Sets `custom_fields`.
    #[must_use]
    pub fn custom_fields(mut self, value: serde_json::Map<String, serde_json::Value>) -> Self {
        self.custom_fields = Some(value);
        self
    }
}

impl Default for UpdateLiveEvent {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for UpdateLiveEvent {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.title {
            o.insert("title".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.description {
            o.insert("description".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.registration_mode {
            o.insert("registration_mode".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.registration_limit {
            o.insert("registration_limit".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.sso_connections {
            o.insert("sso_connections".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.room_features {
            o.insert("room_features".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.custom_fields {
            o.insert("custom_fields".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// The room's features to switch on or off: `chat`, `qa`, `polls`, `reactions`, `cta`
/// (the call to action) and `qa_hold` (new questions wait for your approval). Features
/// left out keep their setting.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UpdateLiveEventRoomFeatures {
    /// `chat`
    pub chat: Option<bool>,
    /// `qa`
    pub qa: Option<bool>,
    /// `polls`
    pub polls: Option<bool>,
    /// `reactions`
    pub reactions: Option<bool>,
    /// `cta`
    pub cta: Option<bool>,
    /// `qa_hold`
    pub qa_hold: Option<bool>,
}

impl UpdateLiveEventRoomFeatures {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { chat: None, qa: None, polls: None, reactions: None, cta: None, qa_hold: None }
    }

    /// Sets `chat`.
    #[must_use]
    pub fn chat(mut self, value: bool) -> Self {
        self.chat = Some(value);
        self
    }

    /// Sets `qa`.
    #[must_use]
    pub fn qa(mut self, value: bool) -> Self {
        self.qa = Some(value);
        self
    }

    /// Sets `polls`.
    #[must_use]
    pub fn polls(mut self, value: bool) -> Self {
        self.polls = Some(value);
        self
    }

    /// Sets `reactions`.
    #[must_use]
    pub fn reactions(mut self, value: bool) -> Self {
        self.reactions = Some(value);
        self
    }

    /// Sets `cta`.
    #[must_use]
    pub fn cta(mut self, value: bool) -> Self {
        self.cta = Some(value);
        self
    }

    /// Sets `qa_hold`.
    #[must_use]
    pub fn qa_hold(mut self, value: bool) -> Self {
        self.qa_hold = Some(value);
        self
    }
}

impl Default for UpdateLiveEventRoomFeatures {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for UpdateLiveEventRoomFeatures {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.chat {
            o.insert("chat".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.qa {
            o.insert("qa".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.polls {
            o.insert("polls".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.reactions {
            o.insert("reactions".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.cta {
            o.insert("cta".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.qa_hold {
            o.insert("qa_hold".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// The custom field values to save on a Live Stream, and the field schema they follow when the
/// save names another one.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UpdateLiveStreamCustomFields {
    /// The id of the field schema the Live Stream's custom fields follow, from
    /// `GET /v1/field-schemas`. Leave it out to keep the schema the Live Stream is on.
    pub field_schema_id: Option<String>,
    /// The Live Stream's custom field values, by field key. They replace all the current
    /// values. Each value must fit its field in the schema; a value that does not fit
    /// returns a 422 that names the field. A value the Live Stream already holds is
    /// accepted unchanged.
    pub custom_fields: serde_json::Map<String, serde_json::Value>,
}

impl UpdateLiveStreamCustomFields {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(custom_fields: serde_json::Map<String, serde_json::Value>) -> Self {
        Self { field_schema_id: None, custom_fields }
    }

    /// Sets `field_schema_id`.
    #[must_use]
    pub fn field_schema_id(mut self, value: impl Into<String>) -> Self {
        self.field_schema_id = Some(value.into());
        self
    }
}

impl ToWire for UpdateLiveStreamCustomFields {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.field_schema_id {
            o.insert("field_schema_id".to_owned(), value.to_wire());
        }
        o.insert("custom_fields".to_owned(), self.custom_fields.to_wire());
        Value::Object(o)
    }
}

/// A new scheduled start for an encoder Live Stream that is not live yet, or null to clear it, and
/// optionally a new planned length.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UpdateLiveStreamScheduledStart {
    /// When you plan to start, shown to viewers as a countdown on the watch page. It must be
    /// in the future. Send null to clear it. Only an encoder stream that is not live yet can
    /// change it: a meeting stream's bot is booked for its planned time.
    pub scheduled_start_at: Option<String>,
    /// How long you plan to stream, in minutes, from `scheduled_start_at`. A booking holds
    /// room on a live server for this long and 2 hours more, and moving or lengthening it checks that room
    /// again. Leave it out to keep the current length. It can be no longer than the longest
    /// recording your plan keeps. A stream still live after those 2 hours, or after that longest
    /// recording, is cut off.
    pub planned_minutes: Option<Option<i64>>,
}

impl UpdateLiveStreamScheduledStart {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(scheduled_start_at: Option<String>) -> Self {
        Self { scheduled_start_at, planned_minutes: None }
    }

    /// Sets `planned_minutes`. Pass `None` to send null.
    #[must_use]
    pub fn planned_minutes(mut self, value: Option<i64>) -> Self {
        self.planned_minutes = Some(value);
        self
    }
}

impl ToWire for UpdateLiveStreamScheduledStart {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("scheduled_start_at".to_owned(), self.scheduled_start_at.to_wire());
        if let Some(value) = &self.planned_minutes {
            o.insert("planned_minutes".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// A field left out stays as it is. The start time moves only before the Screening starts, and the
/// list and the loop change while it plays only for a channel.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UpdateScreening {
    /// When the first Video starts, in UTC. Only a Screening that has not started takes a
    /// new start time.
    pub starts_at: Option<String>,
    /// The Videos to play, in order. Each must be a Video of your Team that is ready to play
    /// and has a length. A Video may appear more than once. At most 500.
    pub items: Option<Vec<UpdateScreeningItem>>,
    /// The Screening's name, shown on its page and embed. At most 255 characters.
    pub title: Option<String>,
    /// The words shown where a live stream shows its LIVE pill, 1 to 40 characters. Null
    /// shows "Pre-recorded". It changes on the page and embed at once.
    pub label: Option<Option<String>>,
    /// True to start the list again after its last Video. While the Screening plays, the
    /// change waits for the Video playing now to end, as a list change does. The Pro plan
    /// keeps one looping Screening scheduled or playing at a time.
    pub loops: Option<bool>,
}

impl UpdateScreening {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new() -> Self {
        Self { starts_at: None, items: None, title: None, label: None, loops: None }
    }

    /// Sets `starts_at`.
    #[must_use]
    pub fn starts_at(mut self, value: impl Into<String>) -> Self {
        self.starts_at = Some(value.into());
        self
    }

    /// Sets `items`.
    #[must_use]
    pub fn items(mut self, value: Vec<UpdateScreeningItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Sets `title`.
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Sets `label`. Pass `None` to send null.
    #[must_use]
    pub fn label(mut self, value: Option<String>) -> Self {
        self.label = Some(value);
        self
    }

    /// Sets `loops`.
    #[must_use]
    pub fn loops(mut self, value: bool) -> Self {
        self.loops = Some(value);
        self
    }
}

impl Default for UpdateScreening {
    fn default() -> Self {
        Self::new()
    }
}

impl ToWire for UpdateScreening {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(value) = &self.starts_at {
            o.insert("starts_at".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.items {
            o.insert("items".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.title {
            o.insert("title".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.label {
            o.insert("label".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.loops {
            o.insert("loops".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// Update screening item.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UpdateScreeningItem {
    /// `video_id`
    pub video_id: String,
}

impl UpdateScreeningItem {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(video_id: impl Into<String>) -> Self {
        Self { video_id: video_id.into() }
    }
}

impl ToWire for UpdateScreeningItem {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("video_id".to_owned(), self.video_id.to_wire());
        Value::Object(o)
    }
}

/// Upload event file.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UploadEventFile {
    /// The file to share with viewers: a PDF of at most 20 MB. The type is read from the
    /// content, not from the name. Viewers see the name the file is sent with.
    pub file: crate::FilePart,
}

impl UploadEventFile {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(file: crate::FilePart) -> Self {
        Self { file }
    }
}

impl UploadEventFile {
    pub(crate) fn to_form(&self) -> crate::http::Form {
        let mut form = crate::http::Form::new();
        form.file("file", &self.file);
        form
    }
}

/// A Video's editable metadata: its title, its description in Markdown, its tags, and an
/// optional orientation that overrides how the player frames the Video.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideoMetadata {
    /// The Video's title, at most 255 characters.
    pub title: String,
    /// A longer description of the Video in Markdown, at most 5000 characters. Send null to
    /// clear it.
    pub description: Option<Option<String>>,
    /// The Video's tags, which replace its current ones: up to 20, each at most 50
    /// characters both as sent and after normalization. The field is required; send an empty list to remove every tag.
    pub tags: Vec<String>,
    /// `orientation`
    pub orientation: Option<Option<VideoOrientation>>,
    /// The id of the field schema the Video's custom fields follow, from
    /// `GET /v1/field-schemas`. Leave it out, together with `custom_fields`, to keep the
    /// schema and the values as they are.
    pub field_schema_id: Option<String>,
    /// The Video's custom field values, by field key. They replace all the current values.
    /// Each value must fit its field in the schema; a value that does not fit returns a
    /// 422 that names the field. A value the Video already holds is accepted unchanged.
    /// Required when you send `field_schema_id`.
    pub custom_fields: Option<serde_json::Map<String, serde_json::Value>>,
    /// Whether the Video gives its `search_markup`, so search engines can find it on the
    /// pages that embed it. Only the owner or an admin may send it, and an API Token only
    /// when the person who made it was the owner or an admin then; anyone else gets a 403.
    /// Leave it out to keep the switch as it is.
    pub search_listing: Option<bool>,
}

impl VideoMetadata {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(title: impl Into<String>, tags: Vec<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            tags,
            orientation: None,
            field_schema_id: None,
            custom_fields: None,
            search_listing: None,
        }
    }

    /// Sets `description`. Pass `None` to send null.
    #[must_use]
    pub fn description(mut self, value: Option<String>) -> Self {
        self.description = Some(value);
        self
    }

    /// Sets `orientation`. Pass `None` to send null.
    #[must_use]
    pub fn orientation(mut self, value: Option<VideoOrientation>) -> Self {
        self.orientation = Some(value);
        self
    }

    /// Sets `field_schema_id`.
    #[must_use]
    pub fn field_schema_id(mut self, value: impl Into<String>) -> Self {
        self.field_schema_id = Some(value.into());
        self
    }

    /// Sets `custom_fields`.
    #[must_use]
    pub fn custom_fields(mut self, value: serde_json::Map<String, serde_json::Value>) -> Self {
        self.custom_fields = Some(value);
        self
    }

    /// Sets `search_listing`.
    #[must_use]
    pub fn search_listing(mut self, value: bool) -> Self {
        self.search_listing = Some(value);
        self
    }
}

impl ToWire for VideoMetadata {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("title".to_owned(), self.title.to_wire());
        if let Some(value) = &self.description {
            o.insert("description".to_owned(), value.to_wire());
        }
        o.insert("tags".to_owned(), self.tags.to_wire());
        if let Some(value) = &self.orientation {
            o.insert("orientation".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.field_schema_id {
            o.insert("field_schema_id".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.custom_fields {
            o.insert("custom_fields".to_owned(), value.to_wire());
        }
        if let Some(value) = &self.search_listing {
            o.insert("search_listing".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

/// A webhook endpoint: the URL to deliver to, the events it subscribes to, and whether it is
/// active. The dashboard accepts the same body.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WebhookEndpointInput {
    /// The HTTPS address Lakeview sends events to, at most 2048 characters. It must be a
    /// public address.
    pub url: String,
    /// The events this endpoint receives, at least one: event names such as
    /// `processing.completed`, a family wildcard such as `livestream.*`, or `*` for every
    /// lifecycle event. `*` leaves out `operation.succeeded` and `operation.failed`: add
    /// `operation.*` or name the one you want.
    pub subscriptions: Vec<WebhookSubscription>,
    /// `active` to send events here, `disabled` to stop. Defaults to `active`.
    pub status: Option<WebhookEndpointStatus>,
}

impl WebhookEndpointInput {
    /// Starts from the fields the API requires; the methods below set the others.
    pub fn new(url: impl Into<String>, subscriptions: Vec<WebhookSubscription>) -> Self {
        Self { url: url.into(), subscriptions, status: None }
    }

    /// Sets `status`.
    #[must_use]
    pub fn status(mut self, value: WebhookEndpointStatus) -> Self {
        self.status = Some(value);
        self
    }
}

impl ToWire for WebhookEndpointInput {
    fn to_wire(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("url".to_owned(), self.url.to_wire());
        o.insert("subscriptions".to_owned(), self.subscriptions.to_wire());
        if let Some(value) = &self.status {
            o.insert("status".to_owned(), value.to_wire());
        }
        Value::Object(o)
    }
}

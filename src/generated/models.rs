// Written by scripts/generate.py from api.json. Do not edit.

use crate::wire::{self, Doc, FromWire, ToWire, WireError};
use serde_json::Value;
/// `auto` when Lakeview generated the Asset, `manual` when a person wrote it. Null when
/// it doesn't apply.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AssetOrigin {
    /// `auto`
    Auto,
    /// `manual`
    Manual,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl AssetOrigin {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for AssetOrigin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for AssetOrigin {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "auto" => Self::Auto,
            "manual" => Self::Manual,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for AssetOrigin {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `pending` while the Asset is made, `ready` once its file can be used, `failed` if
/// making it failed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AssetStatus {
    /// `pending`
    Pending,
    /// `ready`
    Ready,
    /// `failed`
    Failed,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl AssetStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pending => "pending",
            Self::Ready => "ready",
            Self::Failed => "failed",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for AssetStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for AssetStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "pending" => Self::Pending,
            "ready" => Self::Ready,
            "failed" => Self::Failed,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for AssetStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// What the Asset is, such as a poster image, a Caption file or a transcript.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AssetType {
    /// `poster`
    Poster,
    /// `poster_alternate`
    PosterAlternate,
    /// `thumbnail`
    Thumbnail,
    /// `storyboard_sprite`
    StoryboardSprite,
    /// `storyboard_vtt`
    StoryboardVtt,
    /// `content_key`
    ContentKey,
    /// `transcription_input`
    TranscriptionInput,
    /// `transcript`
    Transcript,
    /// `transcript_raw`
    TranscriptRaw,
    /// `caption`
    Caption,
    /// `chapters`
    Chapters,
    /// `chapters_vtt`
    ChaptersVtt,
    /// `summary`
    Summary,
    /// `takeaways`
    Takeaways,
    /// `study_guide`
    StudyGuide,
    /// `blog_draft`
    BlogDraft,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl AssetType {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Poster => "poster",
            Self::PosterAlternate => "poster_alternate",
            Self::Thumbnail => "thumbnail",
            Self::StoryboardSprite => "storyboard_sprite",
            Self::StoryboardVtt => "storyboard_vtt",
            Self::ContentKey => "content_key",
            Self::TranscriptionInput => "transcription_input",
            Self::Transcript => "transcript",
            Self::TranscriptRaw => "transcript_raw",
            Self::Caption => "caption",
            Self::Chapters => "chapters",
            Self::ChaptersVtt => "chapters_vtt",
            Self::Summary => "summary",
            Self::Takeaways => "takeaways",
            Self::StudyGuide => "study_guide",
            Self::BlogDraft => "blog_draft",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for AssetType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for AssetType {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "poster" => Self::Poster,
            "poster_alternate" => Self::PosterAlternate,
            "thumbnail" => Self::Thumbnail,
            "storyboard_sprite" => Self::StoryboardSprite,
            "storyboard_vtt" => Self::StoryboardVtt,
            "content_key" => Self::ContentKey,
            "transcription_input" => Self::TranscriptionInput,
            "transcript" => Self::Transcript,
            "transcript_raw" => Self::TranscriptRaw,
            "caption" => Self::Caption,
            "chapters" => Self::Chapters,
            "chapters_vtt" => Self::ChaptersVtt,
            "summary" => Self::Summary,
            "takeaways" => Self::Takeaways,
            "study_guide" => Self::StudyGuide,
            "blog_draft" => Self::BlogDraft,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for AssetType {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// The MIME types an Audio Track upload may declare: the audio types the encoder accepts.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AudioTrackMimeType {
    /// `audio/aac`
    AudioAac,
    /// `audio/mpeg`
    AudioMpeg,
    /// `audio/wav`
    AudioWav,
    /// `audio/x-wav`
    AudioXWav,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl AudioTrackMimeType {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::AudioAac => "audio/aac",
            Self::AudioMpeg => "audio/mpeg",
            Self::AudioWav => "audio/wav",
            Self::AudioXWav => "audio/x-wav",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for AudioTrackMimeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for AudioTrackMimeType {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "audio/aac" => Self::AudioAac,
            "audio/mpeg" => Self::AudioMpeg,
            "audio/wav" => Self::AudioWav,
            "audio/x-wav" => Self::AudioXWav,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for AudioTrackMimeType {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// What a Broadcast shows: a meeting fed in live, the Studio, where the Host and guests go live from the browser, the Host's own encoder (such as OBS) sending to Lakeview, or, for Simulive, a ready Video of the Team played at the published time.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BroadcastSource {
    /// `meeting`
    Meeting,
    /// `video`
    Video,
    /// `studio`
    Studio,
    /// `encoder`
    Encoder,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl BroadcastSource {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Meeting => "meeting",
            Self::Video => "video",
            Self::Studio => "studio",
            Self::Encoder => "encoder",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for BroadcastSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for BroadcastSource {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "meeting" => Self::Meeting,
            "video" => Self::Video,
            "studio" => Self::Studio,
            "encoder" => Self::Encoder,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for BroadcastSource {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// An ability that lets an API token perform the action. Where the action accepts any one of several abilities, this is the first one your token holds.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CapabilityActionAbility {
    /// `videos:read`
    VideosRead,
    /// `videos:write`
    VideosWrite,
    /// `videos:delete`
    VideosDelete,
    /// `folders:read`
    FoldersRead,
    /// `folders:write`
    FoldersWrite,
    /// `uploads:read`
    UploadsRead,
    /// `uploads:write`
    UploadsWrite,
    /// `assets:write`
    AssetsWrite,
    /// `live:read`
    LiveRead,
    /// `live:write`
    LiveWrite,
    /// `operations:read`
    OperationsRead,
    /// `operations:write`
    OperationsWrite,
    /// `playback:read`
    PlaybackRead,
    /// `team:read`
    TeamRead,
    /// `team:write`
    TeamWrite,
    /// `origins:write`
    OriginsWrite,
    /// `webhooks:write`
    WebhooksWrite,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl CapabilityActionAbility {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::VideosRead => "videos:read",
            Self::VideosWrite => "videos:write",
            Self::VideosDelete => "videos:delete",
            Self::FoldersRead => "folders:read",
            Self::FoldersWrite => "folders:write",
            Self::UploadsRead => "uploads:read",
            Self::UploadsWrite => "uploads:write",
            Self::AssetsWrite => "assets:write",
            Self::LiveRead => "live:read",
            Self::LiveWrite => "live:write",
            Self::OperationsRead => "operations:read",
            Self::OperationsWrite => "operations:write",
            Self::PlaybackRead => "playback:read",
            Self::TeamRead => "team:read",
            Self::TeamWrite => "team:write",
            Self::OriginsWrite => "origins:write",
            Self::WebhooksWrite => "webhooks:write",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for CapabilityActionAbility {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for CapabilityActionAbility {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "videos:read" => Self::VideosRead,
            "videos:write" => Self::VideosWrite,
            "videos:delete" => Self::VideosDelete,
            "folders:read" => Self::FoldersRead,
            "folders:write" => Self::FoldersWrite,
            "uploads:read" => Self::UploadsRead,
            "uploads:write" => Self::UploadsWrite,
            "assets:write" => Self::AssetsWrite,
            "live:read" => Self::LiveRead,
            "live:write" => Self::LiveWrite,
            "operations:read" => Self::OperationsRead,
            "operations:write" => Self::OperationsWrite,
            "playback:read" => Self::PlaybackRead,
            "team:read" => Self::TeamRead,
            "team:write" => Self::TeamWrite,
            "origins:write" => Self::OriginsWrite,
            "webhooks:write" => Self::WebhooksWrite,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for CapabilityActionAbility {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// The Plan feature the action needs, or null when every Plan has it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CapabilityActionFeature {
    /// `semantic_search`
    SemanticSearch,
    /// `additional_track_transcription`
    AdditionalTrackTranscription,
    /// `caption_translation`
    CaptionTranslation,
    /// `live_streaming`
    LiveStreaming,
    /// `screenings`
    Screenings,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl CapabilityActionFeature {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::SemanticSearch => "semantic_search",
            Self::AdditionalTrackTranscription => "additional_track_transcription",
            Self::CaptionTranslation => "caption_translation",
            Self::LiveStreaming => "live_streaming",
            Self::Screenings => "screenings",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for CapabilityActionFeature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for CapabilityActionFeature {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "semantic_search" => Self::SemanticSearch,
            "additional_track_transcription" => Self::AdditionalTrackTranscription,
            "caption_translation" => Self::CaptionTranslation,
            "live_streaming" => Self::LiveStreaming,
            "screenings" => Self::Screenings,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for CapabilityActionFeature {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `queued` when a translation was sent off. `skipped` when nothing was done for this language. `requires_confirmation` when it would overwrite a translation someone edited by hand: nothing is sent or charged until you ask again with `force`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CaptionTranslationStatus {
    /// `queued`
    Queued,
    /// `skipped`
    Skipped,
    /// `requires_confirmation`
    RequiresConfirmation,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl CaptionTranslationStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Queued => "queued",
            Self::Skipped => "skipped",
            Self::RequiresConfirmation => "requires_confirmation",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for CaptionTranslationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for CaptionTranslationStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "queued" => Self::Queued,
            "skipped" => Self::Skipped,
            "requires_confirmation" => Self::RequiresConfirmation,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for CaptionTranslationStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Whether the work may go ahead: `allowed`, `allowed_with_overage` (it goes ahead and is billed as overage), or `denied`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CostEstimateVerdict {
    /// `allowed`
    Allowed,
    /// `allowed_with_overage`
    AllowedWithOverage,
    /// `denied`
    Denied,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl CostEstimateVerdict {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Allowed => "allowed",
            Self::AllowedWithOverage => "allowed_with_overage",
            Self::Denied => "denied",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for CostEstimateVerdict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for CostEstimateVerdict {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "allowed" => Self::Allowed,
            "allowed_with_overage" => Self::AllowedWithOverage,
            "denied" => Self::Denied,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for CostEstimateVerdict {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `create_export_tier`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CreateExportTier {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl CreateExportTier {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for CreateExportTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for CreateExportTier {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for CreateExportTier {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `active` while the link opens, `expired` once `expires_at` has passed, and `revoked`
/// once it has been revoked.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CreatedFolderShareLinkStatus {
    /// `active`
    Active,
    /// `expired`
    Expired,
    /// `revoked`
    Revoked,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl CreatedFolderShareLinkStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for CreatedFolderShareLinkStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for CreatedFolderShareLinkStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "active" => Self::Active,
            "expired" => Self::Expired,
            "revoked" => Self::Revoked,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for CreatedFolderShareLinkStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `active` while the link opens, `expired` once `expires_at` has passed, and `revoked`
/// once it has been revoked.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CreatedWatchLinkStatus {
    /// `active`
    Active,
    /// `expired`
    Expired,
    /// `revoked`
    Revoked,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl CreatedWatchLinkStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for CreatedWatchLinkStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for CreatedWatchLinkStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "active" => Self::Active,
            "expired" => Self::Expired,
            "revoked" => Self::Revoked,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for CreatedWatchLinkStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// What was exported: `video` for a single Video, `library` for every Video of the Team.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportManifestExportScope {
    /// `video`
    Video,
    /// `library`
    Library,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ExportManifestExportScope {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Video => "video",
            Self::Library => "library",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ExportManifestExportScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ExportManifestExportScope {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "video" => Self::Video,
            "library" => Self::Library,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ExportManifestExportScope {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `export_manifest_export_tier`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportManifestExportTier {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ExportManifestExportTier {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ExportManifestExportTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ExportManifestExportTier {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ExportManifestExportTier {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// What the file is: `source` (the original file), `manual_artifact` (an Asset a person uploaded, such as a caption), `asset` (a generated Asset) or `rendition` (a file of an encoded Rendition). The last two can be rebuilt from the Source and are listed only when asked for in `tiers`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportManifestObjectKind {
    /// `source`
    Source,
    /// `manual_artifact`
    ManualArtifact,
    /// `asset`
    Asset,
    /// `rendition`
    Rendition,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ExportManifestObjectKind {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Source => "source",
            Self::ManualArtifact => "manual_artifact",
            Self::Asset => "asset",
            Self::Rendition => "rendition",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ExportManifestObjectKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ExportManifestObjectKind {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "source" => Self::Source,
            "manual_artifact" => Self::ManualArtifact,
            "asset" => Self::Asset,
            "rendition" => Self::Rendition,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ExportManifestObjectKind {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// An archived Video has no Renditions (`video_archived`). A Video can also have no processed version (`no_edition`) or be deleted (`video_deleted`). For `trim_pending`, read the export again once the cut plays.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportManifestSkippedReason {
    /// `video_archived`
    VideoArchived,
    /// `no_edition`
    NoEdition,
    /// `video_deleted`
    VideoDeleted,
    /// `trim_pending`
    TrimPending,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ExportManifestSkippedReason {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::VideoArchived => "video_archived",
            Self::NoEdition => "no_edition",
            Self::VideoDeleted => "video_deleted",
            Self::TrimPending => "trim_pending",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ExportManifestSkippedReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ExportManifestSkippedReason {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "video_archived" => Self::VideoArchived,
            "no_edition" => Self::NoEdition,
            "video_deleted" => Self::VideoDeleted,
            "trim_pending" => Self::TrimPending,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ExportManifestSkippedReason {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `rejected` when Lakeview turned the export down. Null when it failed for an
/// unexpected reason.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportOperationErrorClass {
    /// `rejected`
    Rejected,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ExportOperationErrorClass {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Rejected => "rejected",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ExportOperationErrorClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ExportOperationErrorClass {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "rejected" => Self::Rejected,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ExportOperationErrorClass {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Why it was turned down: `too_many_objects` when the library holds more files
/// than one export may list. Export without `renditions`, or export each Video
/// by itself. Null when it failed for an unexpected reason.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportOperationErrorReason {
    /// `too_many_objects`
    TooManyObjects,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ExportOperationErrorReason {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::TooManyObjects => "too_many_objects",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ExportOperationErrorReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ExportOperationErrorReason {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "too_many_objects" => Self::TooManyObjects,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ExportOperationErrorReason {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// What was exported: `video` for a single Video, `library` for every Video of the Team.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportOperationManifestExportScope {
    /// `video`
    Video,
    /// `library`
    Library,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ExportOperationManifestExportScope {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Video => "video",
            Self::Library => "library",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ExportOperationManifestExportScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ExportOperationManifestExportScope {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "video" => Self::Video,
            "library" => Self::Library,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ExportOperationManifestExportScope {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `export_operation_manifest_export_tier`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportOperationManifestExportTier {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ExportOperationManifestExportTier {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ExportOperationManifestExportTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ExportOperationManifestExportTier {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ExportOperationManifestExportTier {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// What the file is: `source` (the original file), `manual_artifact` (an Asset a person uploaded, such as a caption), `asset` (a generated Asset) or `rendition` (a file of an encoded Rendition). The last two can be rebuilt from the Source and are listed only when asked for in `tiers`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportOperationManifestObjectKind {
    /// `source`
    Source,
    /// `manual_artifact`
    ManualArtifact,
    /// `asset`
    Asset,
    /// `rendition`
    Rendition,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ExportOperationManifestObjectKind {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Source => "source",
            Self::ManualArtifact => "manual_artifact",
            Self::Asset => "asset",
            Self::Rendition => "rendition",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ExportOperationManifestObjectKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ExportOperationManifestObjectKind {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "source" => Self::Source,
            "manual_artifact" => Self::ManualArtifact,
            "asset" => Self::Asset,
            "rendition" => Self::Rendition,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ExportOperationManifestObjectKind {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// An archived Video has no Renditions (`video_archived`). A Video can also have no processed version (`no_edition`) or be deleted (`video_deleted`). For `trim_pending`, read the export again once the cut plays.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportOperationManifestSkippedReason {
    /// `video_archived`
    VideoArchived,
    /// `no_edition`
    NoEdition,
    /// `video_deleted`
    VideoDeleted,
    /// `trim_pending`
    TrimPending,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ExportOperationManifestSkippedReason {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::VideoArchived => "video_archived",
            Self::NoEdition => "no_edition",
            Self::VideoDeleted => "video_deleted",
            Self::TrimPending => "trim_pending",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ExportOperationManifestSkippedReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ExportOperationManifestSkippedReason {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "video_archived" => Self::VideoArchived,
            "no_edition" => Self::NoEdition,
            "video_deleted" => Self::VideoDeleted,
            "trim_pending" => Self::TrimPending,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ExportOperationManifestSkippedReason {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Where the export is: `queued`, `running`, `succeeded` or `failed`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportOperationStatus {
    /// `queued`
    Queued,
    /// `running`
    Running,
    /// `succeeded`
    Succeeded,
    /// `failed`
    Failed,
    /// `cancelled`
    Cancelled,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ExportOperationStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ExportOperationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ExportOperationStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "queued" => Self::Queued,
            "running" => Self::Running,
            "succeeded" => Self::Succeeded,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ExportOperationStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `exports_manifest_for_video_query_tier`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportsManifestForVideoQueryTier {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ExportsManifestForVideoQueryTier {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ExportsManifestForVideoQueryTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ExportsManifestForVideoQueryTier {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ExportsManifestForVideoQueryTier {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `active` while the link opens, `expired` once `expires_at` has passed, and `revoked`
/// once it has been revoked.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FolderShareLinkStatus {
    /// `active`
    Active,
    /// `expired`
    Expired,
    /// `revoked`
    Revoked,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl FolderShareLinkStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for FolderShareLinkStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for FolderShareLinkStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "active" => Self::Active,
            "expired" => Self::Expired,
            "revoked" => Self::Revoked,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for FolderShareLinkStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `folders_create_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FoldersCreateQueryInclude {
    /// `parent`
    Parent,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl FoldersCreateQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Parent => "parent",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for FoldersCreateQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for FoldersCreateQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "parent" => Self::Parent,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for FoldersCreateQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `folders_get_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FoldersGetQueryInclude {
    /// `parent`
    Parent,
    /// `subfolders`
    Subfolders,
    /// `videos`
    Videos,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl FoldersGetQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Parent => "parent",
            Self::Subfolders => "subfolders",
            Self::Videos => "videos",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for FoldersGetQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for FoldersGetQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "parent" => Self::Parent,
            "subfolders" => Self::Subfolders,
            "videos" => Self::Videos,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for FoldersGetQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `folders_list_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FoldersListQueryInclude {
    /// `parent`
    Parent,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl FoldersListQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Parent => "parent",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for FoldersListQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for FoldersListQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "parent" => Self::Parent,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for FoldersListQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `folders_move_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FoldersMoveQueryInclude {
    /// `parent`
    Parent,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl FoldersMoveQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Parent => "parent",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for FoldersMoveQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for FoldersMoveQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "parent" => Self::Parent,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for FoldersMoveQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `folders_update_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FoldersUpdateQueryInclude {
    /// `parent`
    Parent,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl FoldersUpdateQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Parent => "parent",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for FoldersUpdateQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for FoldersUpdateQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "parent" => Self::Parent,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for FoldersUpdateQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `active` while the link plays, `expired` once `expires_at` has passed, and `revoked`
/// once it has been revoked.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HlsLinkStatus {
    /// `active`
    Active,
    /// `expired`
    Expired,
    /// `revoked`
    Revoked,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl HlsLinkStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for HlsLinkStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for HlsLinkStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "active" => Self::Active,
            "expired" => Self::Expired,
            "revoked" => Self::Revoked,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for HlsLinkStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Where the import is: `queued`, `running`, `succeeded` or `failed`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ImportOperationStatus {
    /// `queued`
    Queued,
    /// `running`
    Running,
    /// `succeeded`
    Succeeded,
    /// `failed`
    Failed,
    /// `cancelled`
    Cancelled,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ImportOperationStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ImportOperationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ImportOperationStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "queued" => Self::Queued,
            "running" => Self::Running,
            "succeeded" => Self::Succeeded,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ImportOperationStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// How the event goes live: `encoder` for your own encoder (such as OBS), `meeting` for a
/// meeting the Meeting Bot joins and sends on, `studio` for the Studio in the browser,
/// or `video` for a ready Video played at the start time.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LiveEventSource {
    /// `encoder`
    Encoder,
    /// `meeting`
    Meeting,
    /// `studio`
    Studio,
    /// `video`
    Video,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl LiveEventSource {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Encoder => "encoder",
            Self::Meeting => "meeting",
            Self::Studio => "studio",
            Self::Video => "video",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for LiveEventSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for LiveEventSource {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "encoder" => Self::Encoder,
            "meeting" => Self::Meeting,
            "studio" => Self::Studio,
            "video" => Self::Video,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for LiveEventSource {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Where the event is: `scheduled` (waiting for its start), `connecting` and `ready`
/// (the feed is on its way in), `live` (viewers are watching), `interrupted` (the feed
/// dropped while live), `ended`, `replay_ready` (the replay can be watched), `cancelled`
/// (called off before it aired) or `failed` (it never aired). An event whose replay was
/// deleted is `ended`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LiveEventState {
    /// `scheduled`
    Scheduled,
    /// `connecting`
    Connecting,
    /// `ready`
    Ready,
    /// `live`
    Live,
    /// `interrupted`
    Interrupted,
    /// `ended`
    Ended,
    /// `replay_ready`
    ReplayReady,
    /// `cancelled`
    Cancelled,
    /// `failed`
    Failed,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl LiveEventState {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Scheduled => "scheduled",
            Self::Connecting => "connecting",
            Self::Ready => "ready",
            Self::Live => "live",
            Self::Interrupted => "interrupted",
            Self::Ended => "ended",
            Self::ReplayReady => "replay_ready",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for LiveEventState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for LiveEventState {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "scheduled" => Self::Scheduled,
            "connecting" => Self::Connecting,
            "ready" => Self::Ready,
            "live" => Self::Live,
            "interrupted" => Self::Interrupted,
            "ended" => Self::Ended,
            "replay_ready" => Self::ReplayReady,
            "cancelled" => Self::Cancelled,
            "failed" => Self::Failed,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for LiveEventState {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `live_events_list_query_state`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LiveEventsListQueryState {
    /// `scheduled`
    Scheduled,
    /// `connecting`
    Connecting,
    /// `ready`
    Ready,
    /// `live`
    Live,
    /// `interrupted`
    Interrupted,
    /// `ended`
    Ended,
    /// `replay_ready`
    ReplayReady,
    /// `cancelled`
    Cancelled,
    /// `failed`
    Failed,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl LiveEventsListQueryState {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Scheduled => "scheduled",
            Self::Connecting => "connecting",
            Self::Ready => "ready",
            Self::Live => "live",
            Self::Interrupted => "interrupted",
            Self::Ended => "ended",
            Self::ReplayReady => "replay_ready",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for LiveEventsListQueryState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for LiveEventsListQueryState {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "scheduled" => Self::Scheduled,
            "connecting" => Self::Connecting,
            "ready" => Self::Ready,
            "live" => Self::Live,
            "interrupted" => Self::Interrupted,
            "ended" => Self::Ended,
            "replay_ready" => Self::ReplayReady,
            "cancelled" => Self::Cancelled,
            "failed" => Self::Failed,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for LiveEventsListQueryState {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// How the stream is fed: `encoder` for your own encoder (such as OBS) sending over
/// RTMP, or `meeting_bridge` for a Meeting Bot that joins a meeting and sends it on.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LiveStreamCredentialFeederKind {
    /// `encoder`
    Encoder,
    /// `meeting_bridge`
    MeetingBridge,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl LiveStreamCredentialFeederKind {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Encoder => "encoder",
            Self::MeetingBridge => "meeting_bridge",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for LiveStreamCredentialFeederKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for LiveStreamCredentialFeederKind {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "encoder" => Self::Encoder,
            "meeting_bridge" => Self::MeetingBridge,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for LiveStreamCredentialFeederKind {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Where the stream is in its life, always moving forward in this order, though it can
/// skip a step: `scheduled` (no feed yet), `prep` (the feed is in and you can check it
/// on the monitor page, but viewers can't see it), `live` (viewers can watch), `ended`
/// (the stream is over and no Video holds the recording yet) and `archived` (the
/// recording is a Video, at `video_id`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LiveStreamCredentialStatus {
    /// `scheduled`
    Scheduled,
    /// `prep`
    Prep,
    /// `live`
    Live,
    /// `ended`
    Ended,
    /// `archived`
    Archived,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl LiveStreamCredentialStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Scheduled => "scheduled",
            Self::Prep => "prep",
            Self::Live => "live",
            Self::Ended => "ended",
            Self::Archived => "archived",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for LiveStreamCredentialStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for LiveStreamCredentialStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "scheduled" => Self::Scheduled,
            "prep" => Self::Prep,
            "live" => Self::Live,
            "ended" => Self::Ended,
            "archived" => Self::Archived,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for LiveStreamCredentialStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// How the stream is fed: `encoder` for your own encoder (such as OBS) sending over
/// RTMP, or `meeting_bridge` for a Meeting Bot that joins a meeting and sends it on.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LiveStreamFeederKind {
    /// `encoder`
    Encoder,
    /// `meeting_bridge`
    MeetingBridge,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl LiveStreamFeederKind {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Encoder => "encoder",
            Self::MeetingBridge => "meeting_bridge",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for LiveStreamFeederKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for LiveStreamFeederKind {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "encoder" => Self::Encoder,
            "meeting_bridge" => Self::MeetingBridge,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for LiveStreamFeederKind {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// How quickly a Live Stream reaches viewers. `normal` is played over HLS. `realtime` is sent straight on to viewers over WebRTC (WHEP), with low-latency HLS as a fallback; it has a single quality level and stores no segments. Meeting streams always use `realtime`, and Studio streams, which Lakeview starts itself, may. Any other stream from an encoder uses `normal`. The tier also changes how much capacity a stream reserves.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LiveStreamLatencyTier {
    /// `normal`
    Normal,
    /// `realtime`
    Realtime,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl LiveStreamLatencyTier {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Normal => "normal",
            Self::Realtime => "realtime",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for LiveStreamLatencyTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for LiveStreamLatencyTier {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "normal" => Self::Normal,
            "realtime" => Self::Realtime,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for LiveStreamLatencyTier {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// What sends the feed of an encoder Live Stream, given when it is reserved. A reserve through the API may not say `studio`, and only a Studio stream may use the `realtime` tier: customers' own encoders stay on HLS.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LiveStreamReserveSource {
    /// `encoder`
    Encoder,
    /// `studio`
    Studio,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl LiveStreamReserveSource {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Encoder => "encoder",
            Self::Studio => "studio",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for LiveStreamReserveSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for LiveStreamReserveSource {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "encoder" => Self::Encoder,
            "studio" => Self::Studio,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for LiveStreamReserveSource {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Where the stream is in its life, always moving forward in this order, though it can
/// skip a step: `scheduled` (no feed yet), `prep` (the feed is in and you can check it
/// on the monitor page, but viewers can't see it), `live` (viewers can watch), `ended`
/// (the stream is over and no Video holds the recording yet) and `archived` (the
/// recording is a Video, at `video_id`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LiveStreamStatus {
    /// `scheduled`
    Scheduled,
    /// `prep`
    Prep,
    /// `live`
    Live,
    /// `ended`
    Ended,
    /// `archived`
    Archived,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl LiveStreamStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Scheduled => "scheduled",
            Self::Prep => "prep",
            Self::Live => "live",
            Self::Ended => "ended",
            Self::Archived => "archived",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for LiveStreamStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for LiveStreamStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "scheduled" => Self::Scheduled,
            "prep" => Self::Prep,
            "live" => Self::Live,
            "ended" => Self::Ended,
            "archived" => Self::Archived,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for LiveStreamStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// What the Maker is: `user` for a person in the dashboard, `api_key` for an API Token.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MakerType {
    /// `user`
    User,
    /// `api_key`
    ApiKey,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl MakerType {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::User => "user",
            Self::ApiKey => "api_key",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for MakerType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for MakerType {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "user" => Self::User,
            "api_key" => Self::ApiKey,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for MakerType {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// What the bot captures from the meeting: `speaker` shows whoever is talking, and `gallery` shows everyone in a grid. You choose it when you create the stream. It can't change during the stream, because that would interrupt the feed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MeetingBridgeLayout {
    /// `speaker`
    Speaker,
    /// `gallery`
    Gallery,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl MeetingBridgeLayout {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Speaker => "speaker",
            Self::Gallery => "gallery",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for MeetingBridgeLayout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for MeetingBridgeLayout {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "speaker" => Self::Speaker,
            "gallery" => Self::Gallery,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for MeetingBridgeLayout {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Where the participants' video goes while someone shares their screen: `overlap` puts it over a corner of the shared screen, `beside` puts it next to it, and `hide` leaves only the shared screen. You choose it when you create the stream, and it is fixed from then on. To change it before the meeting, cancel the stream and book a new one.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MeetingBridgeScreenShare {
    /// `overlap`
    Overlap,
    /// `beside`
    Beside,
    /// `hide`
    Hide,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl MeetingBridgeScreenShare {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Overlap => "overlap",
            Self::Beside => "beside",
            Self::Hide => "hide",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for MeetingBridgeScreenShare {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for MeetingBridgeScreenShare {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "overlap" => Self::Overlap,
            "beside" => Self::Beside,
            "hide" => Self::Hide,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for MeetingBridgeScreenShare {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// How the bot that joins the call films it. Speaker shows whoever is talking; Gallery shows everyone in a grid. It is fixed when the stream is booked and cannot change while live. The values match Lakeview's `layout` field.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MeetingLayout {
    /// `speaker`
    Speaker,
    /// `gallery`
    Gallery,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl MeetingLayout {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Speaker => "speaker",
            Self::Gallery => "gallery",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for MeetingLayout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for MeetingLayout {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "speaker" => Self::Speaker,
            "gallery" => Self::Gallery,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for MeetingLayout {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `meeting_start`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MeetingStart {
    /// `now`
    Now,
    /// `scheduled`
    Scheduled,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl MeetingStart {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Now => "now",
            Self::Scheduled => "scheduled",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for MeetingStart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for MeetingStart {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "now" => Self::Now,
            "scheduled" => Self::Scheduled,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for MeetingStart {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Whether the work may go ahead: `allowed`, `allowed_with_overage` (it goes ahead and is billed as overage), or `denied`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OperationCostVerdict {
    /// `allowed`
    Allowed,
    /// `allowed_with_overage`
    AllowedWithOverage,
    /// `denied`
    Denied,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl OperationCostVerdict {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Allowed => "allowed",
            Self::AllowedWithOverage => "allowed_with_overage",
            Self::Denied => "denied",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for OperationCostVerdict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for OperationCostVerdict {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "allowed" => Self::Allowed,
            "allowed_with_overage" => Self::AllowedWithOverage,
            "denied" => Self::Denied,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for OperationCostVerdict {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Where the work stands. `succeeded`, `failed` and `cancelled` are final; poll until you see one of them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OperationStatus {
    /// `queued`
    Queued,
    /// `running`
    Running,
    /// `succeeded`
    Succeeded,
    /// `failed`
    Failed,
    /// `cancelled`
    Cancelled,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl OperationStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for OperationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for OperationStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "queued" => Self::Queued,
            "running" => Self::Running,
            "succeeded" => Self::Succeeded,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for OperationStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Always null: Lakeview gives no reason why work waits, and never sends the words listed here. Poll until `status` is final. The field and its words stay so that existing clients and SDKs keep working.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OperationStatusReason {
    /// `awaiting_capacity`
    AwaitingCapacity,
    /// `awaiting_source_measurement`
    AwaitingSourceMeasurement,
    /// `awaiting_larger_capacity`
    AwaitingLargerCapacity,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl OperationStatusReason {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::AwaitingCapacity => "awaiting_capacity",
            Self::AwaitingSourceMeasurement => "awaiting_source_measurement",
            Self::AwaitingLargerCapacity => "awaiting_larger_capacity",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for OperationStatusReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for OperationStatusReason {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "awaiting_capacity" => Self::AwaitingCapacity,
            "awaiting_source_measurement" => Self::AwaitingSourceMeasurement,
            "awaiting_larger_capacity" => Self::AwaitingLargerCapacity,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for OperationStatusReason {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `operations_cancel_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OperationsCancelQueryInclude {
    /// `subject`
    Subject,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl OperationsCancelQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Subject => "subject",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for OperationsCancelQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for OperationsCancelQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "subject" => Self::Subject,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for OperationsCancelQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `operations_get_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OperationsGetQueryInclude {
    /// `subject`
    Subject,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl OperationsGetQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Subject => "subject",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for OperationsGetQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for OperationsGetQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "subject" => Self::Subject,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for OperationsGetQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// What the job does: `media.transcode_hls` encodes the Source into Renditions and
/// Assets, `media.extract_audio` prepares an audio track for transcription, and
/// `media.encode_audio_track` encodes an uploaded Audio Track.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ProcessingJobKind {
    /// `media.transcode_hls`
    MediaTranscodeHls,
    /// `media.extract_audio`
    MediaExtractAudio,
    /// `media.encode_audio_track`
    MediaEncodeAudioTrack,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ProcessingJobKind {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::MediaTranscodeHls => "media.transcode_hls",
            Self::MediaExtractAudio => "media.extract_audio",
            Self::MediaEncodeAudioTrack => "media.encode_audio_track",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ProcessingJobKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ProcessingJobKind {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "media.transcode_hls" => Self::MediaTranscodeHls,
            "media.extract_audio" => Self::MediaExtractAudio,
            "media.encode_audio_track" => Self::MediaEncodeAudioTrack,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ProcessingJobKind {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Where the job is: `queued`, `processing`, `completed`, `partial` (finished, but some
/// stages failed), `failed`, `cancelled`, or `rejected` (the Source broke a Plan limit, so
/// encoding never ran).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ProcessingJobStatus {
    /// `queued`
    Queued,
    /// `processing`
    Processing,
    /// `completed`
    Completed,
    /// `partial`
    Partial,
    /// `failed`
    Failed,
    /// `cancelled`
    Cancelled,
    /// `rejected`
    Rejected,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ProcessingJobStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Queued => "queued",
            Self::Processing => "processing",
            Self::Completed => "completed",
            Self::Partial => "partial",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Rejected => "rejected",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ProcessingJobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ProcessingJobStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "queued" => Self::Queued,
            "processing" => Self::Processing,
            "completed" => Self::Completed,
            "partial" => Self::Partial,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            "rejected" => Self::Rejected,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ProcessingJobStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Whether this Rendition carries video or audio only.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RenditionKind {
    /// `video`
    Video,
    /// `audio`
    Audio,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl RenditionKind {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for RenditionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for RenditionKind {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "video" => Self::Video,
            "audio" => Self::Audio,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for RenditionKind {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `pending` while the Rendition is encoded, `ready` once it can play, `failed` if
/// encoding it failed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RenditionStatus {
    /// `pending`
    Pending,
    /// `ready`
    Ready,
    /// `failed`
    Failed,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl RenditionStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pending => "pending",
            Self::Ready => "ready",
            Self::Failed => "failed",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for RenditionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for RenditionStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "pending" => Self::Pending,
            "ready" => Self::Ready,
            "failed" => Self::Failed,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for RenditionStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Whether the current settings are pending, applied or refused.
/// After the stream ends, this is the last recorded delivery state.
/// Pending means Lakeview received no confirmation or refusal and will
/// make no further attempts.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RestreamDestinationDelivery {
    /// `applied`
    Applied,
    /// `pending`
    Pending,
    /// `refused`
    Refused,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl RestreamDestinationDelivery {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Applied => "applied",
            Self::Pending => "pending",
            Self::Refused => "refused",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for RestreamDestinationDelivery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for RestreamDestinationDelivery {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "applied" => Self::Applied,
            "pending" => Self::Pending,
            "refused" => Self::Refused,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for RestreamDestinationDelivery {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// For `too_many_destinations`, at most five destinations can be on at once.
/// Remove another one and Lakeview sends these settings again.
/// For `stale`, change this destination or remove it and add it again.
/// Null with `delivery: refused` means Lakeview cannot name the reason.
/// Also null when delivery is pending or applied.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RestreamDestinationDeliveryRefusal {
    /// `stale`
    Stale,
    /// `too_many_destinations`
    TooManyDestinations,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl RestreamDestinationDeliveryRefusal {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Stale => "stale",
            Self::TooManyDestinations => "too_many_destinations",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for RestreamDestinationDeliveryRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for RestreamDestinationDeliveryRefusal {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "stale" => Self::Stale,
            "too_many_destinations" => Self::TooManyDestinations,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for RestreamDestinationDeliveryRefusal {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// The platform: `linkedin`, `youtube`, `facebook` or `other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RestreamDestinationPlatform {
    /// `linkedin`
    Linkedin,
    /// `youtube`
    Youtube,
    /// `facebook`
    Facebook,
    /// `other`
    Other,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl RestreamDestinationPlatform {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Linkedin => "linkedin",
            Self::Youtube => "youtube",
            Self::Facebook => "facebook",
            Self::Other => "other",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for RestreamDestinationPlatform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for RestreamDestinationPlatform {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "linkedin" => Self::Linkedin,
            "youtube" => Self::Youtube,
            "facebook" => Self::Facebook,
            "other" => Self::Other,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for RestreamDestinationPlatform {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `idle` (not pushing), `pushing` (the feed reaches the platform) or `failing` (the
/// push keeps failing and is retried until the stream ends). A move to `failing` sends
/// `livestream.restream_failed`, and a move from `failing` back to `pushing` sends
/// `livestream.restream_recovered`, with this destination's id and the reason in
/// `meta`. Every destination goes back to `idle` when the stream ends.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RestreamDestinationState {
    /// `idle`
    Idle,
    /// `pushing`
    Pushing,
    /// `failing`
    Failing,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl RestreamDestinationState {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Idle => "idle",
            Self::Pushing => "pushing",
            Self::Failing => "failing",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for RestreamDestinationState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for RestreamDestinationState {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "idle" => Self::Idle,
            "pushing" => Self::Pushing,
            "failing" => Self::Failing,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for RestreamDestinationState {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `restream_platform`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RestreamPlatform {
    /// `linkedin`
    Linkedin,
    /// `youtube`
    Youtube,
    /// `facebook`
    Facebook,
    /// `other`
    Other,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl RestreamPlatform {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Linkedin => "linkedin",
            Self::Youtube => "youtube",
            Self::Facebook => "facebook",
            Self::Other => "other",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for RestreamPlatform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for RestreamPlatform {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "linkedin" => Self::Linkedin,
            "youtube" => Self::Youtube,
            "facebook" => Self::Facebook,
            "other" => Self::Other,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for RestreamPlatform {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// The spoken language, as a tag such as `sq`. Leave it out to let the provider detect it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RetranscribeLanguage {
    /// `af`
    Af,
    /// `ar`
    Ar,
    /// `az`
    Az,
    /// `be`
    Be,
    /// `bg`
    Bg,
    /// `bs`
    Bs,
    /// `ca`
    Ca,
    /// `cs`
    Cs,
    /// `cy`
    Cy,
    /// `da`
    Da,
    /// `de`
    De,
    /// `el`
    El,
    /// `en`
    En,
    /// `es`
    Es,
    /// `et`
    Et,
    /// `fa`
    Fa,
    /// `fi`
    Fi,
    /// `fr`
    Fr,
    /// `gl`
    Gl,
    /// `he`
    He,
    /// `hi`
    Hi,
    /// `hr`
    Hr,
    /// `hu`
    Hu,
    /// `hy`
    Hy,
    /// `id`
    Id,
    /// `is`
    Is,
    /// `it`
    It,
    /// `ja`
    Ja,
    /// `kk`
    Kk,
    /// `kn`
    Kn,
    /// `ko`
    Ko,
    /// `lt`
    Lt,
    /// `lv`
    Lv,
    /// `mi`
    Mi,
    /// `mk`
    Mk,
    /// `mr`
    Mr,
    /// `ms`
    Ms,
    /// `ne`
    Ne,
    /// `nl`
    Nl,
    /// `no`
    No,
    /// `pl`
    Pl,
    /// `pt`
    Pt,
    /// `ro`
    Ro,
    /// `ru`
    Ru,
    /// `sk`
    Sk,
    /// `sl`
    Sl,
    /// `sr`
    Sr,
    /// `sv`
    Sv,
    /// `sw`
    Sw,
    /// `ta`
    Ta,
    /// `th`
    Th,
    /// `tl`
    Tl,
    /// `tr`
    Tr,
    /// `uk`
    Uk,
    /// `ur`
    Ur,
    /// `vi`
    Vi,
    /// `zh`
    Zh,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl RetranscribeLanguage {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Af => "af",
            Self::Ar => "ar",
            Self::Az => "az",
            Self::Be => "be",
            Self::Bg => "bg",
            Self::Bs => "bs",
            Self::Ca => "ca",
            Self::Cs => "cs",
            Self::Cy => "cy",
            Self::Da => "da",
            Self::De => "de",
            Self::El => "el",
            Self::En => "en",
            Self::Es => "es",
            Self::Et => "et",
            Self::Fa => "fa",
            Self::Fi => "fi",
            Self::Fr => "fr",
            Self::Gl => "gl",
            Self::He => "he",
            Self::Hi => "hi",
            Self::Hr => "hr",
            Self::Hu => "hu",
            Self::Hy => "hy",
            Self::Id => "id",
            Self::Is => "is",
            Self::It => "it",
            Self::Ja => "ja",
            Self::Kk => "kk",
            Self::Kn => "kn",
            Self::Ko => "ko",
            Self::Lt => "lt",
            Self::Lv => "lv",
            Self::Mi => "mi",
            Self::Mk => "mk",
            Self::Mr => "mr",
            Self::Ms => "ms",
            Self::Ne => "ne",
            Self::Nl => "nl",
            Self::No => "no",
            Self::Pl => "pl",
            Self::Pt => "pt",
            Self::Ro => "ro",
            Self::Ru => "ru",
            Self::Sk => "sk",
            Self::Sl => "sl",
            Self::Sr => "sr",
            Self::Sv => "sv",
            Self::Sw => "sw",
            Self::Ta => "ta",
            Self::Th => "th",
            Self::Tl => "tl",
            Self::Tr => "tr",
            Self::Uk => "uk",
            Self::Ur => "ur",
            Self::Vi => "vi",
            Self::Zh => "zh",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for RetranscribeLanguage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for RetranscribeLanguage {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "af" => Self::Af,
            "ar" => Self::Ar,
            "az" => Self::Az,
            "be" => Self::Be,
            "bg" => Self::Bg,
            "bs" => Self::Bs,
            "ca" => Self::Ca,
            "cs" => Self::Cs,
            "cy" => Self::Cy,
            "da" => Self::Da,
            "de" => Self::De,
            "el" => Self::El,
            "en" => Self::En,
            "es" => Self::Es,
            "et" => Self::Et,
            "fa" => Self::Fa,
            "fi" => Self::Fi,
            "fr" => Self::Fr,
            "gl" => Self::Gl,
            "he" => Self::He,
            "hi" => Self::Hi,
            "hr" => Self::Hr,
            "hu" => Self::Hu,
            "hy" => Self::Hy,
            "id" => Self::Id,
            "is" => Self::Is,
            "it" => Self::It,
            "ja" => Self::Ja,
            "kk" => Self::Kk,
            "kn" => Self::Kn,
            "ko" => Self::Ko,
            "lt" => Self::Lt,
            "lv" => Self::Lv,
            "mi" => Self::Mi,
            "mk" => Self::Mk,
            "mr" => Self::Mr,
            "ms" => Self::Ms,
            "ne" => Self::Ne,
            "nl" => Self::Nl,
            "no" => Self::No,
            "pl" => Self::Pl,
            "pt" => Self::Pt,
            "ro" => Self::Ro,
            "ru" => Self::Ru,
            "sk" => Self::Sk,
            "sl" => Self::Sl,
            "sr" => Self::Sr,
            "sv" => Self::Sv,
            "sw" => Self::Sw,
            "ta" => Self::Ta,
            "th" => Self::Th,
            "tl" => Self::Tl,
            "tr" => Self::Tr,
            "uk" => Self::Uk,
            "ur" => Self::Ur,
            "vi" => Self::Vi,
            "zh" => Self::Zh,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for RetranscribeLanguage {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Where the bot puts the call's camera video while someone shares their screen: over the shared screen, beside it, or nowhere. It is fixed when the stream is booked and cannot change while live. The values match Lakeview's `screen_share` field.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ScreenShareLayout {
    /// `overlap`
    Overlap,
    /// `beside`
    Beside,
    /// `hide`
    Hide,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ScreenShareLayout {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Overlap => "overlap",
            Self::Beside => "beside",
            Self::Hide => "hide",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ScreenShareLayout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ScreenShareLayout {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "overlap" => Self::Overlap,
            "beside" => Self::Beside,
            "hide" => Self::Hide,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ScreenShareLayout {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `scheduled` before `starts_at`, `playing` from then, `ended` once a Screening that does
/// not loop has played its last Video or once every Video in its list is deleted, `cancelled`
/// once cancelled.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ScreeningStatus {
    /// `scheduled`
    Scheduled,
    /// `playing`
    Playing,
    /// `ended`
    Ended,
    /// `cancelled`
    Cancelled,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl ScreeningStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Scheduled => "scheduled",
            Self::Playing => "playing",
            Self::Ended => "ended",
            Self::Cancelled => "cancelled",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for ScreeningStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for ScreeningStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "scheduled" => Self::Scheduled,
            "playing" => Self::Playing,
            "ended" => Self::Ended,
            "cancelled" => Self::Cancelled,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for ScreeningStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `available` when the search ran. `unavailable` when nothing in the search scope
/// has been indexed yet, so there are no moments; try again once the Videos have
/// finished processing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SearchIndexStatus {
    /// `available`
    Available,
    /// `unavailable`
    Unavailable,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl SearchIndexStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Available => "available",
            Self::Unavailable => "unavailable",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for SearchIndexStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for SearchIndexStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "available" => Self::Available,
            "unavailable" => Self::Unavailable,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for SearchIndexStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// How close the projected Overage is to the budget: `under`, then `warn` at 75%,
/// `critical` at 90% and `paused` at 100%. While `paused`, work that would add more
/// Overage is not started. `off` when no budget is set.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TeamOverageBudgetState {
    /// `off`
    Off,
    /// `under`
    Under,
    /// `warn`
    Warn,
    /// `critical`
    Critical,
    /// `paused`
    Paused,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl TeamOverageBudgetState {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Off => "off",
            Self::Under => "under",
            Self::Warn => "warn",
            Self::Critical => "critical",
            Self::Paused => "paused",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for TeamOverageBudgetState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for TeamOverageBudgetState {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "off" => Self::Off,
            "under" => Self::Under,
            "warn" => Self::Warn,
            "critical" => Self::Critical,
            "paused" => Self::Paused,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for TeamOverageBudgetState {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// How close the projected Overage is to the budget: `under`, then `warn` at 75%,
/// `critical` at 90% and `paused` at 100%. While `paused`, work that would add more
/// Overage is not started. `off` when no budget is set.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TeamUsageBudgetState {
    /// `off`
    Off,
    /// `under`
    Under,
    /// `warn`
    Warn,
    /// `critical`
    Critical,
    /// `paused`
    Paused,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl TeamUsageBudgetState {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Off => "off",
            Self::Under => "under",
            Self::Warn => "warn",
            Self::Critical => "critical",
            Self::Paused => "paused",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for TeamUsageBudgetState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for TeamUsageBudgetState {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "off" => Self::Off,
            "under" => Self::Under,
            "warn" => Self::Warn,
            "critical" => Self::Critical,
            "paused" => Self::Paused,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for TeamUsageBudgetState {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// The file formats a Transcript can be exported in. The value is also the file extension.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TranscriptFormat {
    /// `txt`
    Txt,
    /// `srt`
    Srt,
    /// `vtt`
    Vtt,
    /// `json`
    Json,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl TranscriptFormat {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Txt => "txt",
            Self::Srt => "srt",
            Self::Vtt => "vtt",
            Self::Json => "json",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for TranscriptFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for TranscriptFormat {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "txt" => Self::Txt,
            "srt" => Self::Srt,
            "vtt" => Self::Vtt,
            "json" => Self::Json,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for TranscriptFormat {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `open` lets anyone watch, `form` asks people to sign up with a form first, `sso` asks
/// them to sign in with one of your Team's SSO connections. Once someone has registered,
/// how they register can no longer change.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UpdateLiveEventRegistrationMode {
    /// `open`
    Open,
    /// `form`
    Form,
    /// `sso`
    Sso,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl UpdateLiveEventRegistrationMode {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Open => "open",
            Self::Form => "form",
            Self::Sso => "sso",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for UpdateLiveEventRegistrationMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for UpdateLiveEventRegistrationMode {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "open" => Self::Open,
            "form" => Self::Form,
            "sso" => Self::Sso,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for UpdateLiveEventRegistrationMode {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `video` for a new Video, `replace_source` for a new Source on an existing Video,
/// or `audio_track` for an extra Audio Track.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UploadSessionPurpose {
    /// `video`
    Video,
    /// `replace_source`
    ReplaceSource,
    /// `audio_track`
    AudioTrack,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl UploadSessionPurpose {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Video => "video",
            Self::ReplaceSource => "replace_source",
            Self::AudioTrack => "audio_track",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for UploadSessionPurpose {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for UploadSessionPurpose {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "video" => Self::Video,
            "replace_source" => Self::ReplaceSource,
            "audio_track" => Self::AudioTrack,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for UploadSessionPurpose {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `uploading` while parts can be sent, `finalizing` while the parts are joined, then
/// `completed`, or `failed` or `cancelled`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UploadSessionStatus {
    /// `uploading`
    Uploading,
    /// `finalizing`
    Finalizing,
    /// `completed`
    Completed,
    /// `failed`
    Failed,
    /// `cancelled`
    Cancelled,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl UploadSessionStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Uploading => "uploading",
            Self::Finalizing => "finalizing",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for UploadSessionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for UploadSessionStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "uploading" => Self::Uploading,
            "finalizing" => Self::Finalizing,
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for UploadSessionStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `uploads_finalize_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UploadsFinalizeQueryInclude {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// `audio_tracks`
    AudioTracks,
    /// `latest_processing_job`
    LatestProcessingJob,
    /// `folder`
    Folder,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl UploadsFinalizeQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::AudioTracks => "audio_tracks",
            Self::LatestProcessingJob => "latest_processing_job",
            Self::Folder => "folder",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for UploadsFinalizeQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for UploadsFinalizeQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            "audio_tracks" => Self::AudioTracks,
            "latest_processing_job" => Self::LatestProcessingJob,
            "folder" => Self::Folder,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for UploadsFinalizeQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// The MIME types a video upload may declare. The browser checks a file against the same list before it starts an upload.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideoMimeType {
    /// `video/mp4`
    VideoMp4,
    /// `video/webm`
    VideoWebm,
    /// `video/quicktime`
    VideoQuicktime,
    /// `video/x-matroska`
    VideoXMatroska,
    /// `video/mp2t`
    VideoMp2t,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideoMimeType {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::VideoMp4 => "video/mp4",
            Self::VideoWebm => "video/webm",
            Self::VideoQuicktime => "video/quicktime",
            Self::VideoXMatroska => "video/x-matroska",
            Self::VideoMp2t => "video/mp2t",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideoMimeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideoMimeType {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "video/mp4" => Self::VideoMp4,
            "video/webm" => Self::VideoWebm,
            "video/quicktime" => Self::VideoQuicktime,
            "video/x-matroska" => Self::VideoXMatroska,
            "video/mp2t" => Self::VideoMp2t,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideoMimeType {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// How the player frames a Video, set by its owner. When it is null, the player works it out from `resolution_width` and `resolution_height`. When it is set, the player uses it whatever the Source's size, for when the detected shape is wrong or you want a different one.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideoOrientation {
    /// `landscape`
    Landscape,
    /// `portrait`
    Portrait,
    /// `square`
    Square,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideoOrientation {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Landscape => "landscape",
            Self::Portrait => "portrait",
            Self::Square => "square",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideoOrientation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideoOrientation {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "landscape" => Self::Landscape,
            "portrait" => Self::Portrait,
            "square" => Self::Square,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideoOrientation {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// How the Video's Source arrived: `uploaded` by you, `imported` from another
/// platform, or `live` when it is the recording of a Live Stream.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideoOrigin {
    /// `uploaded`
    Uploaded,
    /// `imported`
    Imported,
    /// `live`
    Live,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideoOrigin {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Uploaded => "uploaded",
            Self::Imported => "imported",
            Self::Live => "live",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideoOrigin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideoOrigin {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "uploaded" => Self::Uploaded,
            "imported" => Self::Imported,
            "live" => Self::Live,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideoOrigin {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Where the Video is in its life: `pending`, `uploading`, `processing`, `ready` to
/// play, `failed` in processing, `rejected` for breaking a plan or platform limit,
/// `cancelled`, or `archived`. A Video stays `processing` until its playlists are
/// published, a few seconds after its last processing step, while `processing_status`
/// may already say `completed`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideoStatus {
    /// `pending`
    Pending,
    /// `uploading`
    Uploading,
    /// `processing`
    Processing,
    /// `ready`
    Ready,
    /// `failed`
    Failed,
    /// `cancelled`
    Cancelled,
    /// `rejected`
    Rejected,
    /// `archived`
    Archived,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideoStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pending => "pending",
            Self::Uploading => "uploading",
            Self::Processing => "processing",
            Self::Ready => "ready",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Rejected => "rejected",
            Self::Archived => "archived",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideoStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideoStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "pending" => Self::Pending,
            "uploading" => Self::Uploading,
            "processing" => Self::Processing,
            "ready" => Self::Ready,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            "rejected" => Self::Rejected,
            "archived" => Self::Archived,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideoStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_archive_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosArchiveQueryInclude {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// `audio_tracks`
    AudioTracks,
    /// `latest_processing_job`
    LatestProcessingJob,
    /// `folder`
    Folder,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosArchiveQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::AudioTracks => "audio_tracks",
            Self::LatestProcessingJob => "latest_processing_job",
            Self::Folder => "folder",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosArchiveQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosArchiveQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            "audio_tracks" => Self::AudioTracks,
            "latest_processing_job" => Self::LatestProcessingJob,
            "folder" => Self::Folder,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosArchiveQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_create_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosCreateQueryInclude {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// `audio_tracks`
    AudioTracks,
    /// `latest_processing_job`
    LatestProcessingJob,
    /// `folder`
    Folder,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosCreateQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::AudioTracks => "audio_tracks",
            Self::LatestProcessingJob => "latest_processing_job",
            Self::Folder => "folder",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosCreateQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosCreateQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            "audio_tracks" => Self::AudioTracks,
            "latest_processing_job" => Self::LatestProcessingJob,
            "folder" => Self::Folder,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosCreateQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_get_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosGetQueryInclude {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// `audio_tracks`
    AudioTracks,
    /// `latest_processing_job`
    LatestProcessingJob,
    /// `folder`
    Folder,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosGetQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::AudioTracks => "audio_tracks",
            Self::LatestProcessingJob => "latest_processing_job",
            Self::Folder => "folder",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosGetQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosGetQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            "audio_tracks" => Self::AudioTracks,
            "latest_processing_job" => Self::LatestProcessingJob,
            "folder" => Self::Folder,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosGetQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_list_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosListQueryInclude {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// `audio_tracks`
    AudioTracks,
    /// `latest_processing_job`
    LatestProcessingJob,
    /// `folder`
    Folder,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosListQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::AudioTracks => "audio_tracks",
            Self::LatestProcessingJob => "latest_processing_job",
            Self::Folder => "folder",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosListQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosListQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            "audio_tracks" => Self::AudioTracks,
            "latest_processing_job" => Self::LatestProcessingJob,
            "folder" => Self::Folder,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosListQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_list_query_origin`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosListQueryOrigin {
    /// `uploaded`
    Uploaded,
    /// `imported`
    Imported,
    /// `live`
    Live,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosListQueryOrigin {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Uploaded => "uploaded",
            Self::Imported => "imported",
            Self::Live => "live",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosListQueryOrigin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosListQueryOrigin {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "uploaded" => Self::Uploaded,
            "imported" => Self::Imported,
            "live" => Self::Live,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosListQueryOrigin {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_list_query_status`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosListQueryStatus {
    /// `ready`
    Ready,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosListQueryStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ready => "ready",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosListQueryStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosListQueryStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "ready" => Self::Ready,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosListQueryStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_move_to_folder_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosMoveToFolderQueryInclude {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// `audio_tracks`
    AudioTracks,
    /// `latest_processing_job`
    LatestProcessingJob,
    /// `folder`
    Folder,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosMoveToFolderQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::AudioTracks => "audio_tracks",
            Self::LatestProcessingJob => "latest_processing_job",
            Self::Folder => "folder",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosMoveToFolderQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosMoveToFolderQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            "audio_tracks" => Self::AudioTracks,
            "latest_processing_job" => Self::LatestProcessingJob,
            "folder" => Self::Folder,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosMoveToFolderQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_replace_source_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosReplaceSourceQueryInclude {
    /// `subject`
    Subject,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosReplaceSourceQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Subject => "subject",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosReplaceSourceQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosReplaceSourceQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "subject" => Self::Subject,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosReplaceSourceQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_reprocess_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosReprocessQueryInclude {
    /// `subject`
    Subject,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosReprocessQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Subject => "subject",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosReprocessQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosReprocessQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "subject" => Self::Subject,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosReprocessQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_retranscribe_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosRetranscribeQueryInclude {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// `audio_tracks`
    AudioTracks,
    /// `latest_processing_job`
    LatestProcessingJob,
    /// `folder`
    Folder,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosRetranscribeQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::AudioTracks => "audio_tracks",
            Self::LatestProcessingJob => "latest_processing_job",
            Self::Folder => "folder",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosRetranscribeQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosRetranscribeQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            "audio_tracks" => Self::AudioTracks,
            "latest_processing_job" => Self::LatestProcessingJob,
            "folder" => Self::Folder,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosRetranscribeQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_retry_failed_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosRetryFailedQueryInclude {
    /// `subject`
    Subject,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosRetryFailedQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Subject => "subject",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosRetryFailedQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosRetryFailedQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "subject" => Self::Subject,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosRetryFailedQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_transcribe_anyway_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosTranscribeAnywayQueryInclude {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// `audio_tracks`
    AudioTracks,
    /// `latest_processing_job`
    LatestProcessingJob,
    /// `folder`
    Folder,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosTranscribeAnywayQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::AudioTracks => "audio_tracks",
            Self::LatestProcessingJob => "latest_processing_job",
            Self::Folder => "folder",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosTranscribeAnywayQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosTranscribeAnywayQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            "audio_tracks" => Self::AudioTracks,
            "latest_processing_job" => Self::LatestProcessingJob,
            "folder" => Self::Folder,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosTranscribeAnywayQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One of the values the API names for `videos_update_query_include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VideosUpdateQueryInclude {
    /// `renditions`
    Renditions,
    /// `assets`
    Assets,
    /// `audio_tracks`
    AudioTracks,
    /// `latest_processing_job`
    LatestProcessingJob,
    /// `folder`
    Folder,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl VideosUpdateQueryInclude {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renditions => "renditions",
            Self::Assets => "assets",
            Self::AudioTracks => "audio_tracks",
            Self::LatestProcessingJob => "latest_processing_job",
            Self::Folder => "folder",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for VideosUpdateQueryInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for VideosUpdateQueryInclude {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "renditions" => Self::Renditions,
            "assets" => Self::Assets,
            "audio_tracks" => Self::AudioTracks,
            "latest_processing_job" => Self::LatestProcessingJob,
            "folder" => Self::Folder,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for VideosUpdateQueryInclude {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// The client sends one of these presets and the server works out `expires_at`. A client can't send its own date, so a Grant never lasts longer than an offered option. A `Never` link lasts until it is revoked.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WatchLinkExpiry {
    /// `1h`
    V1h,
    /// `24h`
    V24h,
    /// `7d`
    V7d,
    /// `30d`
    V30d,
    /// `none`
    None,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl WatchLinkExpiry {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::V1h => "1h",
            Self::V24h => "24h",
            Self::V7d => "7d",
            Self::V30d => "30d",
            Self::None => "none",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for WatchLinkExpiry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for WatchLinkExpiry {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "1h" => Self::V1h,
            "24h" => Self::V24h,
            "7d" => Self::V7d,
            "30d" => Self::V30d,
            "none" => Self::None,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for WatchLinkExpiry {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `active` while the link opens, `expired` once `expires_at` has passed, and `revoked`
/// once it has been revoked.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WatchLinkStatus {
    /// `active`
    Active,
    /// `expired`
    Expired,
    /// `revoked`
    Revoked,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl WatchLinkStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for WatchLinkStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for WatchLinkStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "active" => Self::Active,
            "expired" => Self::Expired,
            "revoked" => Self::Revoked,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for WatchLinkStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// `active` while events are sent here, `disabled` when they are not. Lakeview disables
/// an endpoint itself after too many deliveries in a row fail every retry; set it back
/// to `active` to resume.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WebhookEndpointStatus {
    /// `active`
    Active,
    /// `disabled`
    Disabled,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl WebhookEndpointStatus {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Disabled => "disabled",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for WebhookEndpointStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for WebhookEndpointStatus {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "active" => Self::Active,
            "disabled" => Self::Disabled,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for WebhookEndpointStatus {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// What a webhook endpoint subscribes to: one event by name, a family wildcard such as `livestream.*`, or `*` for every lifecycle event.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WebhookSubscription {
    /// `*`
    V,
    /// `video.*`
    Video,
    /// `upload.*`
    Upload,
    /// `processing.*`
    Processing,
    /// `livestream.*`
    Livestream,
    /// `screening.*`
    Screening,
    /// `live_event.*`
    LiveEvent,
    /// `registration.*`
    Registration,
    /// `video.created`
    VideoCreated,
    /// `video.updated`
    VideoUpdated,
    /// `video.deleted`
    VideoDeleted,
    /// `video.archived`
    VideoArchived,
    /// `video.source.replaced`
    VideoSourceReplaced,
    /// `upload.completed`
    UploadCompleted,
    /// `upload.failed`
    UploadFailed,
    /// `processing.completed`
    ProcessingCompleted,
    /// `processing.partial`
    ProcessingPartial,
    /// `processing.failed`
    ProcessingFailed,
    /// `processing.stage.completed`
    ProcessingStageCompleted,
    /// `processing.stage.failed`
    ProcessingStageFailed,
    /// `livestream.created`
    LivestreamCreated,
    /// `livestream.feed_connected`
    LivestreamFeedConnected,
    /// `livestream.went_live`
    LivestreamWentLive,
    /// `livestream.feed_disconnected`
    LivestreamFeedDisconnected,
    /// `livestream.feed_reconnected`
    LivestreamFeedReconnected,
    /// `livestream.ended`
    LivestreamEnded,
    /// `livestream.cancelled`
    LivestreamCancelled,
    /// `livestream.archived`
    LivestreamArchived,
    /// `livestream.archive_failed`
    LivestreamArchiveFailed,
    /// `livestream.bridge.in_call`
    LivestreamBridgeInCall,
    /// `livestream.bridge.admission_denied`
    LivestreamBridgeAdmissionDenied,
    /// `livestream.bridge.removed_from_call`
    LivestreamBridgeRemovedFromCall,
    /// `livestream.bridge.no_media`
    LivestreamBridgeNoMedia,
    /// `livestream.scheduling_failed`
    LivestreamSchedulingFailed,
    /// `livestream.restream_failed`
    LivestreamRestreamFailed,
    /// `livestream.restream_recovered`
    LivestreamRestreamRecovered,
    /// `screening.started`
    ScreeningStarted,
    /// `screening.ended`
    ScreeningEnded,
    /// `live_event.scheduled`
    LiveEventScheduled,
    /// `live_event.started`
    LiveEventStarted,
    /// `live_event.ended`
    LiveEventEnded,
    /// `live_event.cancelled`
    LiveEventCancelled,
    /// `live_event.replay_ready`
    LiveEventReplayReady,
    /// `registration.created`
    RegistrationCreated,
    /// `registration.cancelled`
    RegistrationCancelled,
    /// `operation.*`
    Operation,
    /// `operation.succeeded`
    OperationSucceeded,
    /// `operation.failed`
    OperationFailed,
    /// A value this version of the SDK does not know.
    Unknown(String),
}

impl WebhookSubscription {
    /// The value as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::V => "*",
            Self::Video => "video.*",
            Self::Upload => "upload.*",
            Self::Processing => "processing.*",
            Self::Livestream => "livestream.*",
            Self::Screening => "screening.*",
            Self::LiveEvent => "live_event.*",
            Self::Registration => "registration.*",
            Self::VideoCreated => "video.created",
            Self::VideoUpdated => "video.updated",
            Self::VideoDeleted => "video.deleted",
            Self::VideoArchived => "video.archived",
            Self::VideoSourceReplaced => "video.source.replaced",
            Self::UploadCompleted => "upload.completed",
            Self::UploadFailed => "upload.failed",
            Self::ProcessingCompleted => "processing.completed",
            Self::ProcessingPartial => "processing.partial",
            Self::ProcessingFailed => "processing.failed",
            Self::ProcessingStageCompleted => "processing.stage.completed",
            Self::ProcessingStageFailed => "processing.stage.failed",
            Self::LivestreamCreated => "livestream.created",
            Self::LivestreamFeedConnected => "livestream.feed_connected",
            Self::LivestreamWentLive => "livestream.went_live",
            Self::LivestreamFeedDisconnected => "livestream.feed_disconnected",
            Self::LivestreamFeedReconnected => "livestream.feed_reconnected",
            Self::LivestreamEnded => "livestream.ended",
            Self::LivestreamCancelled => "livestream.cancelled",
            Self::LivestreamArchived => "livestream.archived",
            Self::LivestreamArchiveFailed => "livestream.archive_failed",
            Self::LivestreamBridgeInCall => "livestream.bridge.in_call",
            Self::LivestreamBridgeAdmissionDenied => "livestream.bridge.admission_denied",
            Self::LivestreamBridgeRemovedFromCall => "livestream.bridge.removed_from_call",
            Self::LivestreamBridgeNoMedia => "livestream.bridge.no_media",
            Self::LivestreamSchedulingFailed => "livestream.scheduling_failed",
            Self::LivestreamRestreamFailed => "livestream.restream_failed",
            Self::LivestreamRestreamRecovered => "livestream.restream_recovered",
            Self::ScreeningStarted => "screening.started",
            Self::ScreeningEnded => "screening.ended",
            Self::LiveEventScheduled => "live_event.scheduled",
            Self::LiveEventStarted => "live_event.started",
            Self::LiveEventEnded => "live_event.ended",
            Self::LiveEventCancelled => "live_event.cancelled",
            Self::LiveEventReplayReady => "live_event.replay_ready",
            Self::RegistrationCreated => "registration.created",
            Self::RegistrationCancelled => "registration.cancelled",
            Self::Operation => "operation.*",
            Self::OperationSucceeded => "operation.succeeded",
            Self::OperationFailed => "operation.failed",
            Self::Unknown(value) => value,
        }
    }
}

impl std::fmt::Display for WebhookSubscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromWire for WebhookSubscription {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::Unknown(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(match wire::text(v)? {
            "*" => Self::V,
            "video.*" => Self::Video,
            "upload.*" => Self::Upload,
            "processing.*" => Self::Processing,
            "livestream.*" => Self::Livestream,
            "screening.*" => Self::Screening,
            "live_event.*" => Self::LiveEvent,
            "registration.*" => Self::Registration,
            "video.created" => Self::VideoCreated,
            "video.updated" => Self::VideoUpdated,
            "video.deleted" => Self::VideoDeleted,
            "video.archived" => Self::VideoArchived,
            "video.source.replaced" => Self::VideoSourceReplaced,
            "upload.completed" => Self::UploadCompleted,
            "upload.failed" => Self::UploadFailed,
            "processing.completed" => Self::ProcessingCompleted,
            "processing.partial" => Self::ProcessingPartial,
            "processing.failed" => Self::ProcessingFailed,
            "processing.stage.completed" => Self::ProcessingStageCompleted,
            "processing.stage.failed" => Self::ProcessingStageFailed,
            "livestream.created" => Self::LivestreamCreated,
            "livestream.feed_connected" => Self::LivestreamFeedConnected,
            "livestream.went_live" => Self::LivestreamWentLive,
            "livestream.feed_disconnected" => Self::LivestreamFeedDisconnected,
            "livestream.feed_reconnected" => Self::LivestreamFeedReconnected,
            "livestream.ended" => Self::LivestreamEnded,
            "livestream.cancelled" => Self::LivestreamCancelled,
            "livestream.archived" => Self::LivestreamArchived,
            "livestream.archive_failed" => Self::LivestreamArchiveFailed,
            "livestream.bridge.in_call" => Self::LivestreamBridgeInCall,
            "livestream.bridge.admission_denied" => Self::LivestreamBridgeAdmissionDenied,
            "livestream.bridge.removed_from_call" => Self::LivestreamBridgeRemovedFromCall,
            "livestream.bridge.no_media" => Self::LivestreamBridgeNoMedia,
            "livestream.scheduling_failed" => Self::LivestreamSchedulingFailed,
            "livestream.restream_failed" => Self::LivestreamRestreamFailed,
            "livestream.restream_recovered" => Self::LivestreamRestreamRecovered,
            "screening.started" => Self::ScreeningStarted,
            "screening.ended" => Self::ScreeningEnded,
            "live_event.scheduled" => Self::LiveEventScheduled,
            "live_event.started" => Self::LiveEventStarted,
            "live_event.ended" => Self::LiveEventEnded,
            "live_event.cancelled" => Self::LiveEventCancelled,
            "live_event.replay_ready" => Self::LiveEventReplayReady,
            "registration.created" => Self::RegistrationCreated,
            "registration.cancelled" => Self::RegistrationCancelled,
            "operation.*" => Self::Operation,
            "operation.succeeded" => Self::OperationSucceeded,
            "operation.failed" => Self::OperationFailed,
            other => Self::Unknown(other.to_owned()),
        })
    }
}

impl ToWire for WebhookSubscription {
    fn to_wire(&self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// Added live event registration.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AddedLiveEventRegistration {
    /// The id.
    pub id: String,
    /// The live event the person registered for.
    pub live_event_id: String,
    /// The person's first name. Null once their details are erased, after the event's
    /// registration retention window.
    pub first_name: Option<String>,
    /// The person's last name. Null once their details are erased.
    pub last_name: Option<String>,
    /// The person's email. Null once their details are erased.
    pub email: Option<String>,
    /// Your own user ID for the person: the `sub` your site signed for the embed, or the ID
    /// your SSO login gave. Null for a person who has only used the sign-up form or been
    /// added through the API. It stays when their details are erased.
    pub external_id: Option<String>,
    /// When the person registered.
    pub registered_at: String,
    /// Whether the person was in the room while the event was live, as the event's
    /// attended list counts it.
    pub attended: bool,
    /// When the person first opened the room. Null until they do.
    pub first_joined_at: Option<String>,
    /// How long the person was in the room while the event was live, in minutes, to one
    /// decimal.
    pub minutes_watched: f64,
    /// The person's own link into the event: to its room on Lakeview, or to your own page when
    /// the event has an embed page address. It lets them in as this person, so send
    /// it to them alone. It is shown only in this response: keep it if you send your own
    /// emails.
    pub join_url: crate::Secret,
}

impl FromWire for AddedLiveEventRegistration {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            live_event_id: wire::req(a, "live_event_id")?,
            first_name: wire::opt(a, "first_name")?,
            last_name: wire::opt(a, "last_name")?,
            email: wire::opt(a, "email")?,
            external_id: wire::opt(a, "external_id")?,
            registered_at: wire::req(a, "registered_at")?,
            attended: wire::req(a, "attended")?,
            first_joined_at: wire::opt(a, "first_joined_at")?,
            minutes_watched: wire::req(a, "minutes_watched")?,
            join_url: wire::req(a, "join_url")?,
        })
    }
}

/// Api token.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ApiToken {
    /// The id.
    pub id: String,
    /// The name you gave the token, to tell your tokens apart.
    pub name: String,
    /// The `resource:verb` abilities the token carries.
    pub abilities: Vec<String>,
    /// When the token was last used, or null if it never has been.
    pub last_used_at: Option<String>,
    /// When the token was created.
    pub created_at: String,
}

impl FromWire for ApiToken {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            name: wire::req(a, "name")?,
            abilities: wire::req(a, "abilities")?,
            last_used_at: wire::opt(a, "last_used_at")?,
            created_at: wire::req(a, "created_at")?,
        })
    }
}

/// Asset.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Asset {
    /// The id.
    pub id: String,
    /// What the Asset is, such as a poster image, a Caption file or a transcript.
    pub r#type: AssetType,
    /// The language of a text Asset, such as a Caption or transcript. Null when the Asset
    /// has no language.
    pub language: Option<String>,
    /// Numbers the alternate thumbnails from 1, so you can tell them apart. Null for every
    /// other type.
    pub ordinal: Option<i64>,
    /// `pending` while the Asset is made, `ready` once its file can be used, `failed` if
    /// making it failed.
    pub status: AssetStatus,
    /// `auto` when Lakeview generated the Asset, `manual` when a person wrote it. Null when
    /// it doesn't apply.
    pub origin: AssetOrigin,
}

impl FromWire for Asset {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            r#type: wire::req(a, "type")?,
            language: wire::opt(a, "language")?,
            ordinal: wire::opt(a, "ordinal")?,
            status: wire::req(a, "status")?,
            origin: wire::req(a, "origin")?,
        })
    }
}

/// Audio track.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AudioTrack {
    /// The id.
    pub id: String,
    /// The track's number within the Video. For a track that came in the Source file it is
    /// the stream's index there; an uploaded track takes the lowest number no track uses yet.
    pub key: String,
    /// The name shown in the player's audio menu, or null if none was given.
    pub label: Option<String>,
    /// The track's language, such as `en`, or null if it is unknown. It is a display field:
    /// the track's identity is its `key`, so two tracks can share a language.
    pub language: Option<String>,
    /// Whether this is the Video's primary Audio Track, the one Lakeview transcribes and
    /// captions. A Video has one.
    pub is_primary: bool,
    /// Whether the track can be played yet. It turns true once its audio Rendition is
    /// ready.
    pub is_playable: bool,
}

impl FromWire for AudioTrack {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            key: wire::req(a, "key")?,
            label: wire::opt(a, "label")?,
            language: wire::opt(a, "language")?,
            is_primary: wire::req(a, "is_primary")?,
            is_playable: wire::req(a, "is_playable")?,
        })
    }
}

/// Capability.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Capability {
    /// The id.
    pub id: String,
    /// The actions you may perform, one entry each, filtered to your token's abilities and your Plan.
    pub actions: Vec<CapabilityAction>,
    /// What your Team's Plan includes.
    pub plan: CapabilityPlan,
    /// For a test account's key, when the account is deleted and how a person keeps it. Null for any other key.
    pub test_account: Option<CapabilityTestAccount>,
}

impl FromWire for Capability {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            actions: wire::req(a, "actions")?,
            plan: wire::req(a, "plan")?,
            test_account: wire::opt(a, "test_account")?,
        })
    }
}

/// Capability action.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CapabilityAction {
    /// The action's name, the same name a resource lists in its `meta.available_actions`.
    pub name: String,
    /// An ability that lets an API token perform the action. Where the action accepts any one of several abilities, this is the first one your token holds.
    pub ability: CapabilityActionAbility,
    /// The Plan feature the action needs, or null when every Plan has it.
    pub feature: Option<CapabilityActionFeature>,
    /// The usage meters the action counts against, each with its unit. It names the meters only; send the request as a dry run to see what one call would use.
    pub cost_model: CapabilityActionCostModel,
    /// The request that performs the action: the HTTP method in lowercase and the path as this document writes it.
    pub operation: CapabilityActionOperation,
}

impl FromWire for CapabilityAction {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            name: wire::req(o, "name")?,
            ability: wire::req(o, "ability")?,
            feature: wire::opt(o, "feature")?,
            cost_model: wire::req(o, "cost_model")?,
            operation: wire::req(o, "operation")?,
        })
    }
}

/// The usage meters the action counts against, each with its unit. It names the meters only; send the request as a dry run to see what one call would use.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CapabilityActionCostModel {
    /// One entry per usage meter the action counts against. Empty when it counts against none.
    pub meters: Vec<CapabilityActionCostModelMeter>,
}

impl FromWire for CapabilityActionCostModel {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { meters: wire::req(o, "meters")? })
    }
}

/// Capability action cost model meter.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CapabilityActionCostModelMeter {
    /// The name of the usage meter the action counts against.
    pub meter: String,
    /// What the meter counts in, such as `seconds`, `bytes`, or `count` for one each.
    pub unit: String,
}

impl FromWire for CapabilityActionCostModelMeter {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { meter: wire::req(o, "meter")?, unit: wire::req(o, "unit")? })
    }
}

/// The request that performs the action: the HTTP method in lowercase and the path as this document writes it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CapabilityActionOperation {
    /// The HTTP method, in lowercase.
    pub method: String,
    /// The path as this document writes it, with a placeholder such as `{video}` for each id you fill in.
    pub path: String,
}

impl FromWire for CapabilityActionOperation {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { method: wire::req(o, "method")?, path: wire::req(o, "path")? })
    }
}

/// What your Team's Plan includes.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CapabilityPlan {
    /// Whether your Plan has webinars (Live events).
    pub webinars: bool,
    /// Whether your Plan has the Studio.
    pub studio: bool,
}

impl FromWire for CapabilityPlan {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { webinars: wire::req(o, "webinars")?, studio: wire::req(o, "studio")? })
    }
}

/// For a test account's key, when the account is deleted and how a person keeps it. Null for any other key.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CapabilityTestAccount {
    /// When the test account is deleted, with its Videos.
    pub expires_at: String,
    /// The link a person opens to keep the account. Null when the account has no such link.
    pub claim_url: Option<crate::Secret>,
}

impl FromWire for CapabilityTestAccount {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { expires_at: wire::req(o, "expires_at")?, claim_url: wire::opt(o, "claim_url")? })
    }
}

/// Caption translation.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CaptionTranslation {
    /// The id.
    pub id: String,
    /// The target language, as a BCP 47 tag from `target_languages`.
    pub language: String,
    /// `queued` when a translation was sent off. `skipped` when nothing was done for this language. `requires_confirmation` when it would overwrite a translation someone edited by hand: nothing is sent or charged until you ask again with `force`.
    pub status: CaptionTranslationStatus,
    /// Why the language was skipped or needs confirmation, or null when it was queued. `same_as_source` when it is the language being translated from, `already_translated` when a caption in that language exists and `retranslate` was not sent, `human_caption` when that caption was uploaded by a person (it is never overwritten, even with `force`; delete that caption to translate the language again), and `edited_translation` with `requires_confirmation`.
    pub detail: Option<String>,
}

impl FromWire for CaptionTranslation {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            language: wire::req(a, "language")?,
            status: wire::req(a, "status")?,
            detail: wire::opt(a, "detail")?,
        })
    }
}

/// Chapters.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Chapters {
    /// The id.
    pub id: String,
    /// The chapters in time order, with times in seconds. Empty when the Video has none.
    pub chapters: Vec<ChaptersChapter>,
}

impl FromWire for Chapters {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self { id: wire::resource_id(o)?, chapters: wire::req(a, "chapters")? })
    }
}

/// Chapters chapter.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ChaptersChapter {
    /// `start`
    pub start: f64,
    /// `end`
    pub end: f64,
    /// `title`
    pub title: String,
    /// `description`
    pub description: Option<String>,
}

impl FromWire for ChaptersChapter {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            start: wire::req(o, "start")?,
            end: wire::req(o, "end")?,
            title: wire::req(o, "title")?,
            description: wire::opt(o, "description")?,
        })
    }
}

/// Cost estimate.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CostEstimate {
    /// The id.
    pub id: String,
    /// Each usage meter the work counts against, with the quantity it uses and that quantity's unit. On a finished Operation the quantity is what was recorded.
    pub meters: Vec<CostEstimateMeter>,
    /// Whether the work goes past what the Plan includes and is billed as overage. Also true when the overage budget refuses it, because going over that budget means going into overage.
    pub would_incur_overage: bool,
    /// Whether the work is refused because it would go over your overage budget.
    pub would_cross_budget: bool,
    /// Whether the work may go ahead: `allowed`, `allowed_with_overage` (it goes ahead and is billed as overage), or `denied`.
    pub verdict: CostEstimateVerdict,
    /// Why the work was denied: `storage_quota_exceeded`, `feature_not_on_plan`, `provider_budget_exhausted`, `allowance_exceeded`, `overage_limit_reached` or `overage_budget_exceeded`. Null unless `verdict` is `denied`.
    pub reason: Option<String>,
    /// The quantities in `meters` priced at overage rates, in whole cents, or null when none of the meters has a price yet. It prices the whole quantity, not only the part past the Plan, and is an estimate; the invoice sets the final amount.
    pub estimated_cost: Option<i64>,
}

impl FromWire for CostEstimate {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            meters: wire::req(a, "meters")?,
            would_incur_overage: wire::req(a, "would_incur_overage")?,
            would_cross_budget: wire::req(a, "would_cross_budget")?,
            verdict: wire::req(a, "verdict")?,
            reason: wire::opt(a, "reason")?,
            estimated_cost: wire::opt(a, "estimated_cost")?,
        })
    }
}

/// Cost estimate meter.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CostEstimateMeter {
    /// The usage Meter, such as `processing_seconds`, `storage_bytes` or `caption_translations`.
    pub meter: String,
    /// How much of the Meter the work uses, counted in `unit`. On a finished Operation it is what was recorded, not an estimate.
    pub estimated_quantity: i64,
    /// What `estimated_quantity` counts, which depends on the Meter: `seconds` for `processing_seconds`, `bytes` for `storage_bytes`, and `count` for `caption_translations`.
    pub unit: String,
}

impl FromWire for CostEstimateMeter {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            meter: wire::req(o, "meter")?,
            estimated_quantity: wire::req(o, "estimated_quantity")?,
            unit: wire::req(o, "unit")?,
        })
    }
}

/// Created folder share link.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreatedFolderShareLink {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The name you gave the Folder Share Link, to tell your links apart, or null if none was
    /// given.
    pub label: Option<String>,
    /// True when anyone who has the link may also save the source file of each Video it covers,
    /// except a recording whose file can hold more than viewers saw. False when the link is for
    /// watching only. The choice stays true after the team moves to the Free plan, but the link
    /// gives no download there.
    pub allows_download: bool,
    /// `active` while the link opens, `expired` once `expires_at` has passed, and `revoked`
    /// once it has been revoked.
    pub status: CreatedFolderShareLinkStatus,
    /// When the link stops opening, or null if it never expires.
    pub expires_at: Option<String>,
    /// When someone last started playback through the link, or null if nobody has yet.
    pub last_accessed_at: Option<String>,
    /// When the link was created.
    pub created_at: String,
    /// The link to send to viewers, on the viewing address. It is shown only in this
    /// response, so copy it now: it carries the secret that opens the link, which Lakeview
    /// does not keep.
    pub url: crate::Secret,
}

impl FromWire for CreatedFolderShareLink {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            label: wire::opt(a, "label")?,
            allows_download: wire::req(a, "allows_download")?,
            status: wire::req(a, "status")?,
            expires_at: wire::opt(a, "expires_at")?,
            last_accessed_at: wire::opt(a, "last_accessed_at")?,
            created_at: wire::req(a, "created_at")?,
            url: wire::req(a, "url")?,
        })
    }
}

/// Created watch link.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreatedWatchLink {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The name you gave the Watch Link, to tell your links apart, or null if none was
    /// given.
    pub label: Option<String>,
    /// Text drawn over the player for everyone who watches through this link, so a leaked
    /// recording shows who the link was given to. Null when there is no watermark.
    pub viewer_watermark: Option<String>,
    /// True when anyone who has the link may also save the Video's source file. False when
    /// the link is for watching only. The choice stays true after the team moves to the Free
    /// plan, but the link gives no download there.
    pub allows_download: bool,
    /// `active` while the link opens, `expired` once `expires_at` has passed, and `revoked`
    /// once it has been revoked.
    pub status: CreatedWatchLinkStatus,
    /// When the link stops opening, or null if it never expires.
    pub expires_at: Option<String>,
    /// When someone last started playback through the link, or null if nobody has yet.
    pub last_accessed_at: Option<String>,
    /// When the link was created.
    pub created_at: String,
    /// The link to send to viewers, on the viewing address. It is shown only in this
    /// response, so copy it now: it carries the secret that opens the link, which Lakeview
    /// does not keep.
    pub url: crate::Secret,
}

impl FromWire for CreatedWatchLink {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            label: wire::opt(a, "label")?,
            viewer_watermark: wire::opt(a, "viewer_watermark")?,
            allows_download: wire::req(a, "allows_download")?,
            status: wire::req(a, "status")?,
            expires_at: wire::opt(a, "expires_at")?,
            last_accessed_at: wire::opt(a, "last_accessed_at")?,
            created_at: wire::req(a, "created_at")?,
            url: wire::req(a, "url")?,
        })
    }
}

/// Daily row.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct DailyRow {
    /// The id.
    pub id: String,
    /// `video_id`
    pub video_id: String,
    /// The UTC day, as `YYYY-MM-DD`.
    pub date: String,
    /// `plays`
    pub plays: i64,
    /// `loads`
    pub loads: i64,
    /// Distinct viewers. Plays without a `viewer_ref` that share the edge's daily hash of the viewer's IP address and User-Agent, made with a key deleted at the end of the day, count as one viewer. A Play without that hash counts as one viewer.
    pub viewers: i64,
    /// `minutes_watched`
    pub minutes_watched: f64,
    /// The share of sessions that watched to the end, from 0 to 1.
    pub completion_rate: f64,
    /// The mean share of the Video each session watched, from 0 to 1.
    pub average_percent_watched: f64,
    /// When a value on this row last changed.
    pub changed_at: Option<String>,
    /// `video_deleted`
    pub video_deleted: bool,
    /// The Video's current custom field values, by field key, including corrections made
    /// after this day. An empty object when it has none.
    pub custom_fields: serde_json::Map<String, serde_json::Value>,
}

impl FromWire for DailyRow {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            video_id: wire::req(a, "video_id")?,
            date: wire::req(a, "date")?,
            plays: wire::req(a, "plays")?,
            loads: wire::req(a, "loads")?,
            viewers: wire::req(a, "viewers")?,
            minutes_watched: wire::req(a, "minutes_watched")?,
            completion_rate: wire::req(a, "completion_rate")?,
            average_percent_watched: wire::req(a, "average_percent_watched")?,
            changed_at: wire::opt(a, "changed_at")?,
            video_deleted: wire::req(a, "video_deleted")?,
            custom_fields: wire::req(a, "custom_fields")?,
        })
    }
}

/// Duplicate content.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct DuplicateContent {
    /// The id.
    pub id: String,
    /// Whether you already have a Video whose file matches the hash. A match is only a
    /// warning and never blocks an upload.
    pub duplicate: bool,
    /// The `id` and `title` of the Video that matches, or null when there is no match.
    pub video: Option<DuplicateContentVideo>,
}

impl FromWire for DuplicateContent {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self { id: wire::resource_id(o)?, duplicate: wire::req(a, "duplicate")?, video: wire::opt(a, "video")? })
    }
}

/// The `id` and `title` of the Video that matches, or null when there is no match.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct DuplicateContentVideo {
    /// The matching Video's id.
    pub id: String,
    /// The matching Video's title.
    pub title: String,
}

impl FromWire for DuplicateContentVideo {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { id: wire::req(o, "id")?, title: wire::req(o, "title")? })
    }
}

/// Event file.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct EventFile {
    /// The id.
    pub id: String,
    /// The live event the file belongs to.
    pub live_event_id: String,
    /// The name the file was sent with, which viewers see.
    pub name: String,
    /// The size of the file, in bytes.
    pub size_bytes: i64,
    /// The name of the Studio guest who added the file, as they typed it. Null when your
    /// Team added it.
    pub guest_name: Option<String>,
    /// Whether viewers can see the file. A file that is not shared is prepared: only your
    /// Team sees it.
    pub is_shared: bool,
    /// When the file was shared with viewers. Null until it is.
    pub shared_at: Option<String>,
    /// How many times viewers opened or downloaded the file, live and on the replay
    /// together. One person who opens it three times counts as three. Opens by your Team
    /// do not count.
    pub opens_count: i64,
}

impl FromWire for EventFile {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            live_event_id: wire::req(a, "live_event_id")?,
            name: wire::req(a, "name")?,
            size_bytes: wire::req(a, "size_bytes")?,
            guest_name: wire::opt(a, "guest_name")?,
            is_shared: wire::req(a, "is_shared")?,
            shared_at: wire::opt(a, "shared_at")?,
            opens_count: wire::req(a, "opens_count")?,
        })
    }
}

/// Export manifest.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportManifest {
    /// The id.
    pub id: String,
    /// What the export covers and how long its URLs last.
    pub export: ExportManifestExport,
    /// How many Videos and stored files the export holds.
    pub counts: ExportManifestCounts,
    /// The Videos in the export, with the title and description to restore them under.
    pub videos: Vec<ExportManifestVideo>,
    /// One entry per stored file, each with a presigned download URL.
    pub objects: Vec<ExportManifestObject>,
    /// Videos with requested files skipped on this read. Empty when no files were skipped.
    pub skipped: Vec<ExportManifestSkipped>,
}

impl FromWire for ExportManifest {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            export: wire::req(a, "export")?,
            counts: wire::req(a, "counts")?,
            videos: wire::req(a, "videos")?,
            objects: wire::req(a, "objects")?,
            skipped: wire::req(a, "skipped")?,
        })
    }
}

/// How many Videos and stored files the export holds.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportManifestCounts {
    /// How many Videos the export holds.
    pub videos: i64,
    /// How many stored files the export holds.
    pub objects: i64,
}

impl FromWire for ExportManifestCounts {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { videos: wire::req(o, "videos")?, objects: wire::req(o, "objects")? })
    }
}

/// What the export covers and how long its URLs last.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportManifestExport {
    /// What was exported: `video` for a single Video, `library` for every Video of the Team.
    pub scope: ExportManifestExportScope,
    /// The extra kinds of file you asked for: `renditions`, `assets`, both or neither.
    pub tiers: Vec<ExportManifestExportTier>,
    /// How long the download URLs stay valid, in seconds. Fetch the manifest again for fresh URLs.
    pub expires_in_seconds: i64,
}

impl FromWire for ExportManifestExport {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            scope: wire::req(o, "scope")?,
            tiers: wire::req(o, "tiers")?,
            expires_in_seconds: wire::req(o, "expires_in_seconds")?,
        })
    }
}

/// Export manifest object.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportManifestObject {
    /// The Video the file belongs to.
    pub video_id: String,
    /// What the file is: `source` (the original file), `manual_artifact` (an Asset a person uploaded, such as a caption), `asset` (a generated Asset) or `rendition` (a file of an encoded Rendition). The last two can be rebuilt from the Source and are listed only when asked for in `tiers`.
    pub kind: ExportManifestObjectKind,
    /// The Asset's type for an Asset, the resolution label for a Rendition file, and null for the Source.
    pub r#type: Option<String>,
    /// The Asset's language, such as `en`, or null when it has none.
    pub language: Option<String>,
    /// The file's path in storage. Use it to name the file you download.
    pub key: String,
    /// A presigned URL to download the file from. It stops working after `export.expires_in_seconds`.
    pub url: crate::PresignedUrl,
}

impl FromWire for ExportManifestObject {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            video_id: wire::req(o, "video_id")?,
            kind: wire::req(o, "kind")?,
            r#type: wire::opt(o, "type")?,
            language: wire::opt(o, "language")?,
            key: wire::req(o, "key")?,
            url: wire::req(o, "url")?,
        })
    }
}

/// Export manifest skipped.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportManifestSkipped {
    /// The id of the Video.
    pub video_id: String,
    /// The title of the Video.
    pub title: String,
    /// An archived Video has no Renditions (`video_archived`). A Video can also have no processed version (`no_edition`) or be deleted (`video_deleted`). For `trim_pending`, read the export again once the cut plays.
    pub reason: ExportManifestSkippedReason,
}

impl FromWire for ExportManifestSkipped {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { video_id: wire::req(o, "video_id")?, title: wire::req(o, "title")?, reason: wire::req(o, "reason")? })
    }
}

/// Export manifest video.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportManifestVideo {
    /// The Video's id.
    pub id: String,
    /// The Video's title.
    pub title: String,
    /// The Video's description, or null if it has none.
    pub description: Option<String>,
}

impl FromWire for ExportManifestVideo {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { id: wire::req(o, "id")?, title: wire::req(o, "title")?, description: wire::opt(o, "description")? })
    }
}

/// Export operation.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportOperation {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The kind of Operation. Always `export`.
    pub r#type: String,
    /// Where the export is: `queued`, `running`, `succeeded` or `failed`.
    pub status: ExportOperationStatus,
    /// How much the export holds: the number of `videos` and of stored `objects` in it. Both
    /// are 0 until the export has been built. They are as built: a Video deleted since
    /// still counts.
    pub rollup: ExportOperationRollup,
    /// Why the export failed, in the same shape as an Operation's `error`. Null unless it
    /// has failed.
    pub error: Option<ExportOperationError>,
    /// How many seconds to wait before polling again. Null once the export has succeeded or
    /// failed, when there is nothing more to wait for.
    pub poll_after_seconds: Option<i64>,
    /// The list of download URLs, once the export has succeeded. Null until then, and on the answer that starts the export. The URLs are signed again on every poll, so poll again to replace an expired one.
    pub manifest: Option<ExportOperationManifest>,
}

impl FromWire for ExportOperation {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            r#type: wire::req(a, "type")?,
            status: wire::req(a, "status")?,
            rollup: wire::req(a, "rollup")?,
            error: wire::opt(a, "error")?,
            poll_after_seconds: wire::opt(a, "poll_after_seconds")?,
            manifest: wire::opt(a, "manifest")?,
        })
    }
}

/// Why the export failed, in the same shape as an Operation's `error`. Null unless it
/// has failed.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportOperationError {
    /// `rejected` when Lakeview turned the export down. Null when it failed for an
    /// unexpected reason.
    pub class: Option<ExportOperationErrorClass>,
    /// Why it was turned down: `too_many_objects` when the library holds more files
    /// than one export may list. Export without `renditions`, or export each Video
    /// by itself. Null when it failed for an unexpected reason.
    pub reason: Option<ExportOperationErrorReason>,
}

impl FromWire for ExportOperationError {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { class: wire::opt(o, "class")?, reason: wire::opt(o, "reason")? })
    }
}

/// The list of download URLs, once the export has succeeded. Null until then, and on the answer that starts the export. The URLs are signed again on every poll, so poll again to replace an expired one.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportOperationManifest {
    /// What the export covers and how long its URLs last.
    pub export: ExportOperationManifestExport,
    /// How many Videos and stored files the export held when it was built. A Video deleted or taken down since still counts, so these can be higher than the lists.
    pub counts: ExportOperationManifestCounts,
    /// The Videos in the export, with the title and description to restore them under.
    pub videos: Vec<ExportOperationManifestVideo>,
    /// One entry per stored file, each with a presigned download URL.
    pub objects: Vec<ExportOperationManifestObject>,
    /// Videos with requested files skipped on this read. Empty when no files were skipped.
    pub skipped: Vec<ExportOperationManifestSkipped>,
}

impl FromWire for ExportOperationManifest {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            export: wire::req(o, "export")?,
            counts: wire::req(o, "counts")?,
            videos: wire::req(o, "videos")?,
            objects: wire::req(o, "objects")?,
            skipped: wire::req(o, "skipped")?,
        })
    }
}

/// How many Videos and stored files the export held when it was built. A Video deleted or taken down since still counts, so these can be higher than the lists.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportOperationManifestCounts {
    /// How many Videos the export holds.
    pub videos: i64,
    /// How many stored files the export holds.
    pub objects: i64,
}

impl FromWire for ExportOperationManifestCounts {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { videos: wire::req(o, "videos")?, objects: wire::req(o, "objects")? })
    }
}

/// What the export covers and how long its URLs last.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportOperationManifestExport {
    /// What was exported: `video` for a single Video, `library` for every Video of the Team.
    pub scope: ExportOperationManifestExportScope,
    /// The extra kinds of file you asked for: `renditions`, `assets`, both or neither.
    pub tiers: Vec<ExportOperationManifestExportTier>,
    /// How long the download URLs stay valid, in seconds. Fetch the manifest again for fresh URLs.
    pub expires_in_seconds: i64,
}

impl FromWire for ExportOperationManifestExport {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            scope: wire::req(o, "scope")?,
            tiers: wire::req(o, "tiers")?,
            expires_in_seconds: wire::req(o, "expires_in_seconds")?,
        })
    }
}

/// Export operation manifest object.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportOperationManifestObject {
    /// The Video the file belongs to.
    pub video_id: String,
    /// What the file is: `source` (the original file), `manual_artifact` (an Asset a person uploaded, such as a caption), `asset` (a generated Asset) or `rendition` (a file of an encoded Rendition). The last two can be rebuilt from the Source and are listed only when asked for in `tiers`.
    pub kind: ExportOperationManifestObjectKind,
    /// The Asset's type for an Asset, the resolution label for a Rendition file, and null for the Source.
    pub r#type: Option<String>,
    /// The Asset's language, such as `en`, or null when it has none.
    pub language: Option<String>,
    /// The file's path in storage. Use it to name the file you download.
    pub key: String,
    /// A presigned URL to download the file from. It stops working after `export.expires_in_seconds`.
    pub url: crate::PresignedUrl,
}

impl FromWire for ExportOperationManifestObject {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            video_id: wire::req(o, "video_id")?,
            kind: wire::req(o, "kind")?,
            r#type: wire::opt(o, "type")?,
            language: wire::opt(o, "language")?,
            key: wire::req(o, "key")?,
            url: wire::req(o, "url")?,
        })
    }
}

/// Export operation manifest skipped.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportOperationManifestSkipped {
    /// The id of the Video.
    pub video_id: String,
    /// The title of the Video.
    pub title: String,
    /// An archived Video has no Renditions (`video_archived`). A Video can also have no processed version (`no_edition`) or be deleted (`video_deleted`). For `trim_pending`, read the export again once the cut plays.
    pub reason: ExportOperationManifestSkippedReason,
}

impl FromWire for ExportOperationManifestSkipped {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { video_id: wire::req(o, "video_id")?, title: wire::req(o, "title")?, reason: wire::req(o, "reason")? })
    }
}

/// Export operation manifest video.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportOperationManifestVideo {
    /// The Video's id.
    pub id: String,
    /// The Video's title.
    pub title: String,
    /// The Video's description, or null if it has none.
    pub description: Option<String>,
}

impl FromWire for ExportOperationManifestVideo {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { id: wire::req(o, "id")?, title: wire::req(o, "title")?, description: wire::opt(o, "description")? })
    }
}

/// How much the export holds: the number of `videos` and of stored `objects` in it. Both
/// are 0 until the export has been built. They are as built: a Video deleted since
/// still counts.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportOperationRollup {
    /// How many Videos the export holds. 0 until the export has been built.
    pub videos: i64,
    /// How many stored files the export holds, across its Videos and only of the kinds you
    /// asked to include. 0 until the export has been built.
    pub objects: i64,
}

impl FromWire for ExportOperationRollup {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { videos: wire::req(o, "videos")?, objects: wire::req(o, "objects")? })
    }
}

/// Field schema.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FieldSchema {
    /// The id.
    pub id: String,
    /// The id of the Team the field schema belongs to.
    pub team_id: String,
    /// The field schema's name.
    pub name: String,
    /// Whether this is your Team's default field schema, the one a new Video or Live
    /// Stream follows when you send no `field_schema_id`.
    pub is_default: bool,
    /// The custom fields, in the order the dashboard shows them. `key` is the name to use
    /// in `custom_fields`. `type` is `text`, `number`, `boolean`, `choice` or `choices`.
    /// `multiple` means the field takes a list of values. `choices` lists the allowed
    /// values of a choice field and is empty for any other type.
    pub fields: Vec<FieldSchemaField>,
}

impl FromWire for FieldSchema {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            name: wire::req(a, "name")?,
            is_default: wire::req(a, "is_default")?,
            fields: wire::req(a, "fields")?,
        })
    }
}

/// Field schema field.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FieldSchemaField {
    /// `key`
    pub key: String,
    /// `label`
    pub label: String,
    /// `type`
    pub r#type: String,
    /// `required`
    pub required: bool,
    /// `multiple`
    pub multiple: bool,
    /// `choices`
    pub choices: Vec<String>,
}

impl FromWire for FieldSchemaField {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            key: wire::req(o, "key")?,
            label: wire::req(o, "label")?,
            r#type: wire::req(o, "type")?,
            required: wire::req(o, "required")?,
            multiple: wire::req(o, "multiple")?,
            choices: wire::req(o, "choices")?,
        })
    }
}

/// Folder.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Folder {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The Folder's name, shown in the library.
    pub name: String,
    /// The Folder this one is inside, or null at the top level of the library.
    pub parent_id: Option<String>,
    /// When the Folder was created.
    pub created_at: String,
    /// When the Folder was last changed.
    pub updated_at: String,
    /// Filled from the answer's `included` resources, when the API sends them.
    pub parent: Option<Box<Folder>>,
    /// Only the Folders directly inside this one.
    pub subfolders: Vec<Folder>,
    /// Only the Videos directly in this Folder, not in Folders inside it.
    pub videos: Vec<Video>,
    /// How many Videos are directly in this Folder. Videos in Folders inside it are not counted.
    pub videos_count: Option<i64>,
    /// How many Folders are directly in this Folder. Sent only in the Folder read.
    pub subfolders_count: Option<i64>,
}

impl FromWire for Folder {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let m = wire::own_meta(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            name: wire::req(a, "name")?,
            parent_id: wire::opt(a, "parent_id")?,
            created_at: wire::req(a, "created_at")?,
            updated_at: wire::req(a, "updated_at")?,
            parent: wire::related_one(o, "parent", doc)?,
            subfolders: wire::related_many(o, "subfolders", doc)?,
            videos: wire::related_many(o, "videos", doc)?,
            videos_count: wire::opt(m, "videos_count")?,
            subfolders_count: wire::opt(m, "subfolders_count")?,
        })
    }
}

/// Folder share link.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FolderShareLink {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The name you gave the Folder Share Link, to tell your links apart, or null if none was
    /// given.
    pub label: Option<String>,
    /// True when anyone who has the link may also save the source file of each Video it covers,
    /// except a recording whose file can hold more than viewers saw. False when the link is for
    /// watching only. The choice stays true after the team moves to the Free plan, but the link
    /// gives no download there.
    pub allows_download: bool,
    /// `active` while the link opens, `expired` once `expires_at` has passed, and `revoked`
    /// once it has been revoked.
    pub status: FolderShareLinkStatus,
    /// When the link stops opening, or null if it never expires.
    pub expires_at: Option<String>,
    /// When someone last started playback through the link, or null if nobody has yet.
    pub last_accessed_at: Option<String>,
    /// When the link was created.
    pub created_at: String,
}

impl FromWire for FolderShareLink {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            label: wire::opt(a, "label")?,
            allows_download: wire::req(a, "allows_download")?,
            status: wire::req(a, "status")?,
            expires_at: wire::opt(a, "expires_at")?,
            last_accessed_at: wire::opt(a, "last_accessed_at")?,
            created_at: wire::req(a, "created_at")?,
        })
    }
}

/// Hls link.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct HlsLink {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The Screening the link plays.
    pub screening_id: String,
    /// The name you gave the link, or null if none was given.
    pub label: Option<String>,
    /// The address to give an outside player (a lounge screen, a TV app, VLC). It plays the
    /// whole list once, from its first Video; the player loops it if it is set to.
    pub url: crate::Secret,
    /// `active` while the link plays, `expired` once `expires_at` has passed, and `revoked`
    /// once it has been revoked.
    pub status: HlsLinkStatus,
    /// When the link stops playing, or null if it never expires.
    pub expires_at: Option<String>,
    /// When a player last used the link, or null if none has yet.
    pub last_accessed_at: Option<String>,
    /// The Plays counted through the link: one for each Video a screen starts, at most once
    /// a day for each screen. Screens behind one address with the same player count as one.
    pub plays: i64,
    /// When a screen last started a Video through the link, or null if none has yet.
    pub last_played_at: Option<String>,
    /// When the link was created.
    pub created_at: String,
}

impl FromWire for HlsLink {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            screening_id: wire::req(a, "screening_id")?,
            label: wire::opt(a, "label")?,
            url: wire::req(a, "url")?,
            status: wire::req(a, "status")?,
            expires_at: wire::opt(a, "expires_at")?,
            last_accessed_at: wire::opt(a, "last_accessed_at")?,
            plays: wire::req(a, "plays")?,
            last_played_at: wire::opt(a, "last_played_at")?,
            created_at: wire::req(a, "created_at")?,
        })
    }
}

/// Import operation.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ImportOperation {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The kind of Operation. Always `import`.
    pub r#type: String,
    /// Where the import is: `queued`, `running`, `succeeded` or `failed`.
    pub status: ImportOperationStatus,
    /// The import's Videos counted by outcome: `total`, and how many have `landed` in your
    /// library, `failed`, or were `skipped` because they are already in it. The rest are still
    /// being pulled.
    pub rollup: ImportOperationRollup,
    /// The ids of the Videos this import put in your library. Empty until the first one
    /// lands. Fetch each with `GET /videos/{video}`. A Video deleted since answers 404
    /// there, and drops out of this list once it is purged.
    pub video_ids: Vec<String>,
    /// Why files could not be imported, as one entry per reason with its count. Empty
    /// while nothing has failed. The reasons: `blocked_address` (the URL points at a
    /// private or internal address), `unreadable` (the source refused the file or has
    /// none there, such as a 403 or a 404), `too_large`, `empty`, `interrupted`,
    /// `too_slow` (the download took almost an hour), `server_full` (Lakeview had no
    /// room to receive the file; try again later), `storage_full`, `overage_limit_reached`, `reconnect_required`,
    /// `vimeo_file_unavailable` and `unexpected`.
    pub failures: Vec<ImportOperationFailure>,
    /// How many seconds to wait before polling again. Null once the import has succeeded or
    /// failed, when there is nothing more to wait for.
    pub poll_after_seconds: Option<i64>,
}

impl FromWire for ImportOperation {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            r#type: wire::req(a, "type")?,
            status: wire::req(a, "status")?,
            rollup: wire::req(a, "rollup")?,
            video_ids: wire::req(a, "video_ids")?,
            failures: wire::req(a, "failures")?,
            poll_after_seconds: wire::opt(a, "poll_after_seconds")?,
        })
    }
}

/// Import operation failure.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ImportOperationFailure {
    /// Why the files failed, such as `blocked_address` or `unreadable`.
    pub reason: String,
    /// How many files failed for this reason.
    pub count: i64,
}

impl FromWire for ImportOperationFailure {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { reason: wire::req(o, "reason")?, count: wire::req(o, "count")? })
    }
}

/// The import's Videos counted by outcome: `total`, and how many have `landed` in your
/// library, `failed`, or were `skipped` because they are already in it. The rest are still
/// being pulled.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ImportOperationRollup {
    /// How many Videos the import is bringing in, whatever their state.
    pub total: i64,
    /// How many of them are now in your library.
    pub landed: i64,
    /// How many of them could not be brought in.
    pub failed: i64,
    /// How many of them were skipped because they are already in your library.
    pub skipped: i64,
}

impl FromWire for ImportOperationRollup {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            total: wire::req(o, "total")?,
            landed: wire::req(o, "landed")?,
            failed: wire::req(o, "failed")?,
            skipped: wire::req(o, "skipped")?,
        })
    }
}

/// Live event.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LiveEvent {
    /// The id.
    pub id: String,
    /// The event's name, shown on its page.
    pub title: String,
    /// How the event goes live: `encoder` for your own encoder (such as OBS), `meeting` for a
    /// meeting the Meeting Bot joins and sends on, `studio` for the Studio in the browser,
    /// or `video` for a ready Video played at the start time.
    pub source: LiveEventSource,
    /// Where the event is: `scheduled` (waiting for its start), `connecting` and `ready`
    /// (the feed is on its way in), `live` (viewers are watching), `interrupted` (the feed
    /// dropped while live), `ended`, `replay_ready` (the replay can be watched), `cancelled`
    /// (called off before it aired) or `failed` (it never aired). An event whose replay was
    /// deleted is `ended`.
    pub state: LiveEventState,
    /// When the event is set to start.
    pub scheduled_start_at: String,
    /// How long the event is planned to last, in minutes. It sets the end of the entry in
    /// registrants' calendars. Null when no length was set, for example for an event that
    /// started at once: the entry then lasts an hour. An `encoder`, `meeting` or `studio`
    /// event booked for later is cut off 2 hours after its planned end.
    pub planned_minutes: Option<i64>,
    /// The time zone the event's page shows its times in.
    pub timezone: String,
    /// When the event went live. Null until it does.
    pub went_live_at: Option<String>,
    /// When the event ended. Null until it does.
    pub ended_at: Option<String>,
    /// The page you send people to: the sign-up page while people can register, otherwise
    /// the watch page. It is on your Team's own address when you have
    /// one. Null for a `failed` event, which has no page, and for an `embed_only` event,
    /// which people watch on your own site.
    pub page_url: Option<String>,
    /// Whether the event and its replay play only in embeds on your Team's allowed sites.
    pub embed_only: bool,
    /// How many people can register for the event. Null for no limit.
    pub registration_limit: Option<i64>,
    /// The Live Stream the event goes live on; go live and end with its calls. Null for a
    /// `video` event, which needs none, and for a `studio` event until the Studio first
    /// opens.
    pub live_stream_id: Option<String>,
    /// The Video viewers watch as the replay: once the event is `replay_ready`, or for a
    /// `video` event, the Video it played once it has ended. Null before then, and again
    /// once the replay is deleted.
    pub replay_video_id: Option<String>,
    /// Where your encoder sends: the server address and the stream key. Set only on the
    /// answer that creates an `encoder` event, and shown once: store the stream key then.
    /// Null on every other answer.
    pub ingest: Option<LiveEventIngest>,
}

impl FromWire for LiveEvent {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            title: wire::req(a, "title")?,
            source: wire::req(a, "source")?,
            state: wire::req(a, "state")?,
            scheduled_start_at: wire::req(a, "scheduled_start_at")?,
            planned_minutes: wire::opt(a, "planned_minutes")?,
            timezone: wire::req(a, "timezone")?,
            went_live_at: wire::opt(a, "went_live_at")?,
            ended_at: wire::opt(a, "ended_at")?,
            page_url: wire::opt(a, "page_url")?,
            embed_only: wire::req(a, "embed_only")?,
            registration_limit: wire::opt(a, "registration_limit")?,
            live_stream_id: wire::opt(a, "live_stream_id")?,
            replay_video_id: wire::opt(a, "replay_video_id")?,
            ingest: wire::opt(a, "ingest")?,
        })
    }
}

/// Where your encoder sends: the server address and the stream key. Set only on the
/// answer that creates an `encoder` event, and shown once: store the stream key then.
/// Null on every other answer.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LiveEventIngest {
    /// The RTMP server address to enter in your encoder.
    pub server_url: String,
    /// The secret key your encoder sends with the feed. Anyone with the key can
    /// broadcast to the event.
    pub stream_key: crate::Secret,
}

impl FromWire for LiveEventIngest {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { server_url: wire::req(o, "server_url")?, stream_key: wire::req(o, "stream_key")? })
    }
}

/// Live event registration.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LiveEventRegistration {
    /// The id.
    pub id: String,
    /// The live event the person registered for.
    pub live_event_id: String,
    /// The person's first name. Null once their details are erased, after the event's
    /// registration retention window.
    pub first_name: Option<String>,
    /// The person's last name. Null once their details are erased.
    pub last_name: Option<String>,
    /// The person's email. Null once their details are erased.
    pub email: Option<String>,
    /// Your own user ID for the person: the `sub` your site signed for the embed, or the ID
    /// your SSO login gave. Null for a person who has only used the sign-up form or been
    /// added through the API. It stays when their details are erased.
    pub external_id: Option<String>,
    /// When the person registered.
    pub registered_at: String,
    /// Whether the person was in the room while the event was live, as the event's
    /// attended list counts it.
    pub attended: bool,
    /// When the person first opened the room. Null until they do.
    pub first_joined_at: Option<String>,
    /// How long the person was in the room while the event was live, in minutes, to one
    /// decimal.
    pub minutes_watched: f64,
}

impl FromWire for LiveEventRegistration {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            live_event_id: wire::req(a, "live_event_id")?,
            first_name: wire::opt(a, "first_name")?,
            last_name: wire::opt(a, "last_name")?,
            email: wire::opt(a, "email")?,
            external_id: wire::opt(a, "external_id")?,
            registered_at: wire::req(a, "registered_at")?,
            attended: wire::req(a, "attended")?,
            first_joined_at: wire::opt(a, "first_joined_at")?,
            minutes_watched: wire::req(a, "minutes_watched")?,
        })
    }
}

/// Live host preview grant.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LiveHostPreviewGrant {
    /// The id.
    pub id: String,
    /// A Playback Token for the stream with `preview: true`. POST it as `{"token": "\<grant>"}` to `pass_url` from a browser page on one of the stream's allowed sites. It works once only.
    pub grant: crate::Secret,
    /// When the grant stops working, in Unix seconds: 120 seconds after it was made. Ask for a new grant for each swap.
    pub exp: i64,
    /// The viewing domain's URL that swaps the grant for a live pass.
    pub pass_url: String,
}

impl FromWire for LiveHostPreviewGrant {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            grant: wire::req(a, "grant")?,
            exp: wire::req(a, "exp")?,
            pass_url: wire::req(a, "pass_url")?,
        })
    }
}

/// Live playback.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LivePlayback {
    /// The id.
    pub id: String,
    /// Whether the stream can be played now. When false, both URLs are null, and
    /// `full` says whether that is because a `realtime` stream is full. A `realtime`
    /// viewer past the limit still gets true, with the normal-latency HLS.
    pub playable: bool,
    /// True when a live `realtime` stream or its box is full right now, so it is not
    /// playable. By default a stream takes 200 people watching at once, and its box 300
    /// across its realtime streams. Past that, a viewer normally gets the stream's
    /// normal-latency HLS in `master_url` instead, and `full` stays false; `full` is true
    /// only when that copy is not available. A viewer who leaves frees the place within
    /// about a minute, so ask again after a minute. Always false for a `normal` stream.
    pub full: bool,
    /// True when a `realtime` stream is at its limit of people watching and this viewer
    /// got its normal-latency HLS in `master_url` instead of a place. Ask again after
    /// about a minute: the viewer gets low latency once a place frees. False at any
    /// other time, also for a viewer who got that HLS by sending `hls_copy=true`.
    pub overflow: bool,
    /// The short-lived HLS playback URL. For a `normal` stream it is set while the
    /// stream is live and for a short time after it ends, so players can finish the last
    /// segments. For a `realtime` stream it is a low-latency HLS URL, set only while the
    /// stream is live. When a `realtime` stream is at its limit of people watching, it is
    /// the stream's normal-latency HLS instead (about 20 seconds behind), with `whep_url`
    /// null. Ask again at the next renewal: a viewer gets low latency once a place frees.
    pub master_url: Option<crate::Secret>,
    /// The WebRTC (WHEP) playback URL for a live `realtime` stream. Play this first and
    /// fall back to `master_url`. Null for a `realtime` viewer past the limit, who plays
    /// the normal-latency HLS in `master_url`. Always null for a `normal` stream.
    pub whep_url: Option<crate::Secret>,
    /// Where to listen for the live transcript of a meeting stream: the public
    /// `channel` and `event` names, and the `connection` details of the Pusher-compatible
    /// socket server. Set only while a meeting stream is live and its feed is connected,
    /// otherwise null. Always null for the stream of an Event that requires registration,
    /// also when the Team lets the API give its playback addresses:
    /// its transcript goes only to the people in the Event's room, and no public channel
    /// carries it.
    pub transcript: Option<LivePlaybackTranscript>,
}

impl FromWire for LivePlayback {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            playable: wire::req(a, "playable")?,
            full: wire::req(a, "full")?,
            overflow: wire::req(a, "overflow")?,
            master_url: wire::opt(a, "master_url")?,
            whep_url: wire::opt(a, "whep_url")?,
            transcript: wire::opt(a, "transcript")?,
        })
    }
}

/// Where to listen for the live transcript of a meeting stream: the public
/// `channel` and `event` names, and the `connection` details of the Pusher-compatible
/// socket server. Set only while a meeting stream is live and its feed is connected,
/// otherwise null. Always null for the stream of an Event that requires registration,
/// also when the Team lets the API give its playback addresses:
/// its transcript goes only to the people in the Event's room, and no public channel
/// carries it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LivePlaybackTranscript {
    /// The public channel to subscribe to. Each stream has its own.
    pub channel: String,
    /// The event to listen for on the channel. Each one carries a transcribed utterance.
    pub event: String,
    /// What a Pusher client needs to connect to the socket server.
    pub connection: LivePlaybackTranscriptConnection,
}

impl FromWire for LivePlaybackTranscript {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            channel: wire::req(o, "channel")?,
            event: wire::req(o, "event")?,
            connection: wire::req(o, "connection")?,
        })
    }
}

/// What a Pusher client needs to connect to the socket server.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LivePlaybackTranscriptConnection {
    /// The public app key to give the Pusher client. It is not a secret.
    pub key: String,
    /// The socket server's host name.
    pub host: String,
    /// The socket server's port.
    pub port: i64,
    /// `https` for a secure connection (wss), or `http` for a plain one (ws).
    pub scheme: String,
}

impl FromWire for LivePlaybackTranscriptConnection {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            key: wire::req(o, "key")?,
            host: wire::req(o, "host")?,
            port: wire::req(o, "port")?,
            scheme: wire::req(o, "scheme")?,
        })
    }
}

/// Live row.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LiveRow {
    /// The id.
    pub id: String,
    /// `live_stream_id`
    pub live_stream_id: String,
    /// The Video the live was recorded to. Null until the live has a recording. The replay counts on that Video's Daily Rows.
    pub recording_video_id: Option<String>,
    /// The UTC day, as `YYYY-MM-DD`.
    pub date: String,
    /// `plays`
    pub plays: i64,
    /// `loads`
    pub loads: i64,
    /// Distinct live viewers. Plays without a `viewer_ref` that share the edge's daily hash of the viewer's IP address and User-Agent, made with a key deleted at the end of the day, count as one viewer. A Play without that hash counts as one viewer.
    pub viewers: i64,
    /// `minutes_watched`
    pub minutes_watched: f64,
    /// The share of sessions that watched to the end, from 0 to 1. Null until the live has ended.
    pub completion_rate: Option<f64>,
    /// The mean share of the live each session watched, from 0 to 1. Null until the live has ended.
    pub average_percent_watched: Option<f64>,
    /// When a value on this row last changed.
    pub changed_at: Option<String>,
}

impl FromWire for LiveRow {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            live_stream_id: wire::req(a, "live_stream_id")?,
            recording_video_id: wire::opt(a, "recording_video_id")?,
            date: wire::req(a, "date")?,
            plays: wire::req(a, "plays")?,
            loads: wire::req(a, "loads")?,
            viewers: wire::req(a, "viewers")?,
            minutes_watched: wire::req(a, "minutes_watched")?,
            completion_rate: wire::opt(a, "completion_rate")?,
            average_percent_watched: wire::opt(a, "average_percent_watched")?,
            changed_at: wire::opt(a, "changed_at")?,
        })
    }
}

/// Live stream.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LiveStream {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The stream's name, shown on its watch page.
    pub title: String,
    /// The stream's custom field values, by field key. An empty object when it has none. The
    /// fields come from its field schema.
    pub custom_fields: serde_json::Map<String, serde_json::Value>,
    /// The id of the field schema the custom fields follow, or null when your Team has no
    /// field schemas. `GET /v1/field-schemas` lists the schemas.
    pub field_schema_id: Option<String>,
    /// The keys of the custom fields whose value does not fit the field schema: a required
    /// field with no value, or a value kept from before the schema changed. Empty when
    /// every field fits.
    pub not_matching_fields: Vec<String>,
    /// Where the stream is in its life, always moving forward in this order, though it can
    /// skip a step: `scheduled` (no feed yet), `prep` (the feed is in and you can check it
    /// on the monitor page, but viewers can't see it), `live` (viewers can watch), `ended`
    /// (the stream is over and no Video holds the recording yet) and `archived` (the
    /// recording is a Video, at `video_id`).
    pub status: LiveStreamStatus,
    /// How the stream is fed: `encoder` for your own encoder (such as OBS) sending over
    /// RTMP, or `meeting_bridge` for a Meeting Bot that joins a meeting and sends it on.
    pub feeder_kind: LiveStreamFeederKind,
    /// The ID of the Video that holds the stream's recording. It is set once that Video
    /// exists, which can be while the stream is still `ended`, and is null before then.
    pub video_id: Option<String>,
    /// The public watch page on the viewing address. Anyone with the link can open it. An
    /// empty string for the stream of an event that is embed only, which has no such page.
    pub watch_url: String,
    /// The dashboard page of the recorded Video, for the signed-in User who owns it.
    /// Null until the stream reaches `archived`.
    pub video_url: Option<String>,
    /// Whether the stream is kept as a Video when it ends. A `normal` stream keeps every
    /// segment as it runs and archives them into the Video; a `realtime` meeting stream
    /// gets its Video from the meeting recording instead. With it off, no Video is made.
    /// It is always off for a Studio stream, whose replay the Live section uploads from
    /// the Studio's own recording, so `video_url` stays null.
    pub dvr_mode: bool,
    /// True while the recording of an ended `realtime` stream with `dvr_mode` on is still
    /// on its way into a Video. False once the stream reaches `archived`, and false as soon
    /// as no recording can arrive: the processing failed, the meeting platform never
    /// delivered a recording, or the Video was deleted. Use it to tell an `ended` stream
    /// that will get a Video apart from one that won't. It turns false with a
    /// `livestream.archived` or `livestream.archive_failed` webhook, or with `video.deleted`
    /// for a Video deleted before the stream was archived, so there is no need to poll it.
    pub recording_pending: bool,
    /// How far behind the source viewers are. `normal` plays over HLS, about 20
    /// seconds behind. `realtime` is only available on meeting streams and Studio streams. At
    /// present its viewers are about 22 seconds behind.
    pub latency_tier: LiveStreamLatencyTier,
    /// Whether the feed is arriving right now. Losing the feed does not change `status`,
    /// so a `live` stream can briefly have no feed.
    pub feed_connected: bool,
    /// How many people are watching now: the viewing sessions whose player signalled in
    /// the last two minutes, so it trails a join or a leave by up to two minutes. Your own
    /// preview is not counted. Null unless the stream is `live`.
    pub viewers: Option<i64>,
    /// The planned start time, for a stream scheduled ahead of time. Null for a stream
    /// started straight away. A `livestream.scheduling_failed` webhook carries it so you
    /// can tell which planned start failed.
    pub scheduled_start_at: Option<String>,
    /// How long the stream is planned to run, in minutes, from its scheduled start. A
    /// stream booked for later holds room on a live server for this long and 2 hours more, and is then
    /// cut off. Null for a stream with no scheduled start.
    pub planned_minutes: Option<i64>,
    /// Whether the stream's live server is ready for the encoder. `state` is `not_prepared`,
    /// `preparing`, `ready` or `unable`. `prepares_at` says when an unprepared stream is
    /// prepared by itself; prepare it sooner with the prepare action. `reason` says why it is
    /// `unable`, such as `not_bound` or `provider_error`. Null once the stream has a feed or
    /// ended, and for a stream on a server that needs no preparing.
    pub preparation: Option<serde_json::Map<String, serde_json::Value>>,
    /// The RTMP server address to enter in your encoder, with the stream key from the create
    /// response. Moving the scheduled start can change it, so read it again after a move.
    /// Null for a `meeting_bridge` stream, which Lakeview feeds itself, and while no address is assigned.
    pub ingest_server_url: Option<String>,
    /// When the feed was last seen arriving, or null if it never has.
    pub feed_last_seen_at: Option<String>,
    /// When capacity was reserved for the stream, which happens when it is created.
    pub reserved_at: Option<String>,
    /// When the feed first arrived and the stream moved to `prep`, or null if it hasn't.
    pub feed_connected_at: Option<String>,
    /// When the stream went `live` for viewers, or null if it hasn't.
    pub went_live_at: Option<String>,
    /// When the stream `ended`, or null if it hasn't.
    pub ended_at: Option<String>,
    /// When the recording became a Video and the stream moved to `archived`, or null if it
    /// hasn't.
    pub archived_at: Option<String>,
    /// When the stream was created.
    pub created_at: String,
    /// When the stream last changed.
    pub updated_at: String,
    /// The Meeting Bot's status for a meeting stream. Null for an encoder stream.
    /// `status` is the bot's state, `status_label` says it in words, `failure_reason`
    /// explains a failure (null otherwise), `platform` is `zoom`, `teams` or `meet`, and
    /// `in_english` says whether the call was booked as English, which gives it a live
    /// transcript. `recording_source` says which recording the replay came from:
    /// `meeting_provider` or `engine`, and null until one is picked. `participants_told_at`
    /// is when you confirmed that the people in the call are told it is recorded, and
    /// `chat_notice` says whether the bot's own message in the chat was `sent` or `failed`.
    pub bridge: Option<LiveStreamBridge>,
    /// Where else the stream's feed is pushed, oldest first, at most 5. Each has the same
    /// fields as a restream destination, with its `id`.
    pub restream_destinations: Vec<serde_json::Map<String, serde_json::Value>>,
}

impl FromWire for LiveStream {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            title: wire::req(a, "title")?,
            custom_fields: wire::req(a, "custom_fields")?,
            field_schema_id: wire::opt(a, "field_schema_id")?,
            not_matching_fields: wire::req(a, "not_matching_fields")?,
            status: wire::req(a, "status")?,
            feeder_kind: wire::req(a, "feeder_kind")?,
            video_id: wire::opt(a, "video_id")?,
            watch_url: wire::req(a, "watch_url")?,
            video_url: wire::opt(a, "video_url")?,
            dvr_mode: wire::req(a, "dvr_mode")?,
            recording_pending: wire::req(a, "recording_pending")?,
            latency_tier: wire::req(a, "latency_tier")?,
            feed_connected: wire::req(a, "feed_connected")?,
            viewers: wire::opt(a, "viewers")?,
            scheduled_start_at: wire::opt(a, "scheduled_start_at")?,
            planned_minutes: wire::opt(a, "planned_minutes")?,
            preparation: wire::opt(a, "preparation")?,
            ingest_server_url: wire::opt(a, "ingest_server_url")?,
            feed_last_seen_at: wire::opt(a, "feed_last_seen_at")?,
            reserved_at: wire::opt(a, "reserved_at")?,
            feed_connected_at: wire::opt(a, "feed_connected_at")?,
            went_live_at: wire::opt(a, "went_live_at")?,
            ended_at: wire::opt(a, "ended_at")?,
            archived_at: wire::opt(a, "archived_at")?,
            created_at: wire::req(a, "created_at")?,
            updated_at: wire::req(a, "updated_at")?,
            bridge: wire::opt(a, "bridge")?,
            restream_destinations: wire::req(a, "restream_destinations")?,
        })
    }
}

/// The Meeting Bot's status for a meeting stream. Null for an encoder stream.
/// `status` is the bot's state, `status_label` says it in words, `failure_reason`
/// explains a failure (null otherwise), `platform` is `zoom`, `teams` or `meet`, and
/// `in_english` says whether the call was booked as English, which gives it a live
/// transcript. `recording_source` says which recording the replay came from:
/// `meeting_provider` or `engine`, and null until one is picked. `participants_told_at`
/// is when you confirmed that the people in the call are told it is recorded, and
/// `chat_notice` says whether the bot's own message in the chat was `sent` or `failed`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LiveStreamBridge {
    /// The Meeting Bot's state, such as `joining`, `waiting_room`, `in_call` or `ended`.
    pub status: String,
    /// The same state in words, ready to show to a person.
    pub status_label: String,
    /// What went wrong and what to do about it, when the bot failed or was turned away.
    /// Null otherwise.
    pub failure_reason: Option<String>,
    /// The meeting service: `zoom`, `teams` or `meet`.
    pub platform: String,
    /// Whether the call is in English, as said when it was booked. Only an English call
    /// has a live transcript. Captions for any other call are made from the recording.
    pub in_english: bool,
    /// Which recording the stream's replay came from: `meeting_provider` (the meeting
    /// service's recording) or `engine` (Engine's own recording of the broadcast, used when
    /// the meeting service had none). Null until a recording is picked.
    pub recording_source: Option<String>,
    /// When you confirmed, with `participants_told`, that the people in the call are told
    /// it is recorded and shown live. Null when nobody confirmed it.
    pub participants_told_at: Option<String>,
    /// What became of the message the bot writes in the call's chat when it joins, which
    /// says that the call is recorded and shown live: `sent` or `failed`. `sent` means the
    /// meeting service took it, not that everyone saw it. Null until the bot is in the call.
    pub chat_notice: Option<String>,
}

impl FromWire for LiveStreamBridge {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            status: wire::req(o, "status")?,
            status_label: wire::req(o, "status_label")?,
            failure_reason: wire::opt(o, "failure_reason")?,
            platform: wire::req(o, "platform")?,
            in_english: wire::req(o, "in_english")?,
            recording_source: wire::opt(o, "recording_source")?,
            participants_told_at: wire::opt(o, "participants_told_at")?,
            chat_notice: wire::opt(o, "chat_notice")?,
        })
    }
}

/// Live stream credential.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LiveStreamCredential {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The stream's name, shown on its watch page.
    pub title: String,
    /// The stream's custom field values, by field key. An empty object when it has none. The
    /// fields come from its field schema.
    pub custom_fields: serde_json::Map<String, serde_json::Value>,
    /// The id of the field schema the custom fields follow, or null when your Team has no
    /// field schemas. `GET /v1/field-schemas` lists the schemas.
    pub field_schema_id: Option<String>,
    /// The keys of the custom fields whose value does not fit the field schema: a required
    /// field with no value, or a value kept from before the schema changed. Empty when
    /// every field fits.
    pub not_matching_fields: Vec<String>,
    /// Where the stream is in its life, always moving forward in this order, though it can
    /// skip a step: `scheduled` (no feed yet), `prep` (the feed is in and you can check it
    /// on the monitor page, but viewers can't see it), `live` (viewers can watch), `ended`
    /// (the stream is over and no Video holds the recording yet) and `archived` (the
    /// recording is a Video, at `video_id`).
    pub status: LiveStreamCredentialStatus,
    /// How the stream is fed: `encoder` for your own encoder (such as OBS) sending over
    /// RTMP, or `meeting_bridge` for a Meeting Bot that joins a meeting and sends it on.
    pub feeder_kind: LiveStreamCredentialFeederKind,
    /// The ID of the Video that holds the stream's recording. It is set once that Video
    /// exists, which can be while the stream is still `ended`, and is null before then.
    pub video_id: Option<String>,
    /// The public watch page on the viewing address. Anyone with the link can open it. An
    /// empty string for the stream of an event that is embed only, which has no such page.
    pub watch_url: String,
    /// The dashboard page of the recorded Video, for the signed-in User who owns it.
    /// Null until the stream reaches `archived`.
    pub video_url: Option<String>,
    /// Whether the stream is kept as a Video when it ends. A `normal` stream keeps every
    /// segment as it runs and archives them into the Video; a `realtime` meeting stream
    /// gets its Video from the meeting recording instead. With it off, no Video is made.
    /// It is always off for a Studio stream, whose replay the Live section uploads from
    /// the Studio's own recording, so `video_url` stays null.
    pub dvr_mode: bool,
    /// True while the recording of an ended `realtime` stream with `dvr_mode` on is still
    /// on its way into a Video. False once the stream reaches `archived`, and false as soon
    /// as no recording can arrive: the processing failed, the meeting platform never
    /// delivered a recording, or the Video was deleted. Use it to tell an `ended` stream
    /// that will get a Video apart from one that won't. It turns false with a
    /// `livestream.archived` or `livestream.archive_failed` webhook, or with `video.deleted`
    /// for a Video deleted before the stream was archived, so there is no need to poll it.
    pub recording_pending: bool,
    /// How far behind the source viewers are. `normal` plays over HLS, about 20
    /// seconds behind. `realtime` is only available on meeting streams and Studio streams. At
    /// present its viewers are about 22 seconds behind.
    pub latency_tier: LiveStreamLatencyTier,
    /// Whether the feed is arriving right now. Losing the feed does not change `status`,
    /// so a `live` stream can briefly have no feed.
    pub feed_connected: bool,
    /// How many people are watching now: the viewing sessions whose player signalled in
    /// the last two minutes, so it trails a join or a leave by up to two minutes. Your own
    /// preview is not counted. Null unless the stream is `live`.
    pub viewers: Option<i64>,
    /// The planned start time, for a stream scheduled ahead of time. Null for a stream
    /// started straight away. A `livestream.scheduling_failed` webhook carries it so you
    /// can tell which planned start failed.
    pub scheduled_start_at: Option<String>,
    /// How long the stream is planned to run, in minutes, from its scheduled start. A
    /// stream booked for later holds room on a live server for this long and 2 hours more, and is then
    /// cut off. Null for a stream with no scheduled start.
    pub planned_minutes: Option<i64>,
    /// Whether the stream's live server is ready for the encoder. `state` is `not_prepared`,
    /// `preparing`, `ready` or `unable`. `prepares_at` says when an unprepared stream is
    /// prepared by itself; prepare it sooner with the prepare action. `reason` says why it is
    /// `unable`, such as `not_bound` or `provider_error`. Null once the stream has a feed or
    /// ended, and for a stream on a server that needs no preparing.
    pub preparation: Option<serde_json::Map<String, serde_json::Value>>,
    /// The RTMP server address to enter in your encoder, with the stream key from the create
    /// response. Moving the scheduled start can change it, so read it again after a move.
    /// Null for a `meeting_bridge` stream, which Lakeview feeds itself, and while no address is assigned.
    pub ingest_server_url: Option<String>,
    /// When the feed was last seen arriving, or null if it never has.
    pub feed_last_seen_at: Option<String>,
    /// When capacity was reserved for the stream, which happens when it is created.
    pub reserved_at: Option<String>,
    /// When the feed first arrived and the stream moved to `prep`, or null if it hasn't.
    pub feed_connected_at: Option<String>,
    /// When the stream went `live` for viewers, or null if it hasn't.
    pub went_live_at: Option<String>,
    /// When the stream `ended`, or null if it hasn't.
    pub ended_at: Option<String>,
    /// When the recording became a Video and the stream moved to `archived`, or null if it
    /// hasn't.
    pub archived_at: Option<String>,
    /// When the stream was created.
    pub created_at: String,
    /// When the stream last changed.
    pub updated_at: String,
    /// The Meeting Bot's status for a meeting stream. Null for an encoder stream.
    /// `status` is the bot's state, `status_label` says it in words, `failure_reason`
    /// explains a failure (null otherwise), `platform` is `zoom`, `teams` or `meet`, and
    /// `in_english` says whether the call was booked as English, which gives it a live
    /// transcript. `recording_source` says which recording the replay came from:
    /// `meeting_provider` or `engine`, and null until one is picked. `participants_told_at`
    /// is when you confirmed that the people in the call are told it is recorded, and
    /// `chat_notice` says whether the bot's own message in the chat was `sent` or `failed`.
    pub bridge: Option<LiveStreamCredentialBridge>,
    /// Where else the stream's feed is pushed, oldest first, at most 5. Each has the same
    /// fields as a restream destination, with its `id`.
    pub restream_destinations: Vec<serde_json::Map<String, serde_json::Value>>,
    /// Where your encoder sends the feed: the RTMP server address and the stream key.
    /// Only this response returns the key, so store it now.
    pub ingest: LiveStreamCredentialIngest,
}

impl FromWire for LiveStreamCredential {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            title: wire::req(a, "title")?,
            custom_fields: wire::req(a, "custom_fields")?,
            field_schema_id: wire::opt(a, "field_schema_id")?,
            not_matching_fields: wire::req(a, "not_matching_fields")?,
            status: wire::req(a, "status")?,
            feeder_kind: wire::req(a, "feeder_kind")?,
            video_id: wire::opt(a, "video_id")?,
            watch_url: wire::req(a, "watch_url")?,
            video_url: wire::opt(a, "video_url")?,
            dvr_mode: wire::req(a, "dvr_mode")?,
            recording_pending: wire::req(a, "recording_pending")?,
            latency_tier: wire::req(a, "latency_tier")?,
            feed_connected: wire::req(a, "feed_connected")?,
            viewers: wire::opt(a, "viewers")?,
            scheduled_start_at: wire::opt(a, "scheduled_start_at")?,
            planned_minutes: wire::opt(a, "planned_minutes")?,
            preparation: wire::opt(a, "preparation")?,
            ingest_server_url: wire::opt(a, "ingest_server_url")?,
            feed_last_seen_at: wire::opt(a, "feed_last_seen_at")?,
            reserved_at: wire::opt(a, "reserved_at")?,
            feed_connected_at: wire::opt(a, "feed_connected_at")?,
            went_live_at: wire::opt(a, "went_live_at")?,
            ended_at: wire::opt(a, "ended_at")?,
            archived_at: wire::opt(a, "archived_at")?,
            created_at: wire::req(a, "created_at")?,
            updated_at: wire::req(a, "updated_at")?,
            bridge: wire::opt(a, "bridge")?,
            restream_destinations: wire::req(a, "restream_destinations")?,
            ingest: wire::req(a, "ingest")?,
        })
    }
}

/// The Meeting Bot's status for a meeting stream. Null for an encoder stream.
/// `status` is the bot's state, `status_label` says it in words, `failure_reason`
/// explains a failure (null otherwise), `platform` is `zoom`, `teams` or `meet`, and
/// `in_english` says whether the call was booked as English, which gives it a live
/// transcript. `recording_source` says which recording the replay came from:
/// `meeting_provider` or `engine`, and null until one is picked. `participants_told_at`
/// is when you confirmed that the people in the call are told it is recorded, and
/// `chat_notice` says whether the bot's own message in the chat was `sent` or `failed`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LiveStreamCredentialBridge {
    /// The Meeting Bot's state, such as `joining`, `waiting_room`, `in_call` or `ended`.
    pub status: String,
    /// The same state in words, ready to show to a person.
    pub status_label: String,
    /// What went wrong and what to do about it, when the bot failed or was turned away.
    /// Null otherwise.
    pub failure_reason: Option<String>,
    /// The meeting service: `zoom`, `teams` or `meet`.
    pub platform: String,
    /// Whether the call is in English, as said when it was booked. Only an English call
    /// has a live transcript. Captions for any other call are made from the recording.
    pub in_english: bool,
    /// Which recording the stream's replay came from: `meeting_provider` (the meeting
    /// service's recording) or `engine` (Engine's own recording of the broadcast, used when
    /// the meeting service had none). Null until a recording is picked.
    pub recording_source: Option<String>,
    /// When you confirmed, with `participants_told`, that the people in the call are told
    /// it is recorded and shown live. Null when nobody confirmed it.
    pub participants_told_at: Option<String>,
    /// What became of the message the bot writes in the call's chat when it joins, which
    /// says that the call is recorded and shown live: `sent` or `failed`. `sent` means the
    /// meeting service took it, not that everyone saw it. Null until the bot is in the call.
    pub chat_notice: Option<String>,
}

impl FromWire for LiveStreamCredentialBridge {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            status: wire::req(o, "status")?,
            status_label: wire::req(o, "status_label")?,
            failure_reason: wire::opt(o, "failure_reason")?,
            platform: wire::req(o, "platform")?,
            in_english: wire::req(o, "in_english")?,
            recording_source: wire::opt(o, "recording_source")?,
            participants_told_at: wire::opt(o, "participants_told_at")?,
            chat_notice: wire::opt(o, "chat_notice")?,
        })
    }
}

/// Where your encoder sends the feed: the RTMP server address and the stream key.
/// Only this response returns the key, so store it now.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LiveStreamCredentialIngest {
    /// The RTMP server address to enter in your encoder.
    pub server_url: String,
    /// The secret key your encoder sends with the feed, so Lakeview knows which stream
    /// it is for. Anyone with the key can broadcast to the stream.
    pub stream_key: crate::Secret,
}

impl FromWire for LiveStreamCredentialIngest {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { server_url: wire::req(o, "server_url")?, stream_key: wire::req(o, "stream_key")? })
    }
}

/// Who made a record: a `user` (a person in the dashboard) or an `api_key` (an API Token), with its ID.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Maker {
    /// What the Maker is: `user` for a person in the dashboard, `api_key` for an API Token.
    pub r#type: MakerType,
    /// The ID of that person or API Token.
    pub id: String,
}

impl FromWire for Maker {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { r#type: wire::req(o, "type")?, id: wire::req(o, "id")? })
    }
}

/// Operation.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Operation {
    /// The id.
    pub id: String,
    /// The kind of work this Operation tracks.
    pub r#type: String,
    /// Where the work stands. `succeeded`, `failed` and `cancelled` are final; poll until you see one of them.
    pub status: OperationStatus,
    /// Always null: Lakeview gives no reason why work waits, and never sends the words listed here. Poll until `status` is final. The field and its words stay so that existing clients and SDKs keep working.
    pub status_reason: Option<OperationStatusReason>,
    /// How far the work has got, overall and for each stage.
    pub progress: OperationProgress,
    /// What the work produced, or null until the Operation has succeeded.
    pub result: Option<OperationResult>,
    /// Why the Operation failed, or null unless it has.
    pub error: Option<OperationError>,
    /// How many seconds to wait before polling again, or null once the Operation has finished and there is nothing more to poll for.
    pub poll_after_seconds: Option<i64>,
    /// True when the Operation succeeded with some stages incomplete; they are listed in `result.stages.incomplete`. False in every other case, also while the work is still running.
    pub partial: bool,
    /// What the work used, read back from the usage ledger, or null until the Operation has finished. Its `verdict` is always `allowed`, and `meters` is empty when no usage was recorded.
    pub cost: Option<OperationCost>,
    /// Only in the answer to a replace-source call: how many captions a person wrote or uploaded were kept by the replace. The new Source may not match their timings, so they may need a review. Null in every other answer, also when the same Operation is polled later.
    pub preserved_caption_count: Option<i64>,
    /// The Video the work is for. Only in the answer to a call with `include=subject`.
    pub subject: Option<Box<Video>>,
}

impl FromWire for Operation {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            r#type: wire::req(a, "type")?,
            status: wire::req(a, "status")?,
            status_reason: wire::opt(a, "status_reason")?,
            progress: wire::req(a, "progress")?,
            result: wire::opt(a, "result")?,
            error: wire::opt(a, "error")?,
            poll_after_seconds: wire::opt(a, "poll_after_seconds")?,
            partial: wire::req(a, "partial")?,
            cost: wire::opt(a, "cost")?,
            preserved_caption_count: wire::opt(a, "preserved_caption_count")?,
            subject: wire::related_one(o, "subject", doc)?,
        })
    }
}

/// Operation cost.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct OperationCost {
    /// Each usage meter the work counts against, with the quantity it uses and that quantity's unit. On a finished Operation the quantity is what was recorded.
    pub meters: Vec<OperationCostMeter>,
    /// Whether the work goes past what the Plan includes and is billed as overage. Also true when the overage budget refuses it, because going over that budget means going into overage.
    pub would_incur_overage: bool,
    /// Whether the work is refused because it would go over your overage budget.
    pub would_cross_budget: bool,
    /// Whether the work may go ahead: `allowed`, `allowed_with_overage` (it goes ahead and is billed as overage), or `denied`.
    pub verdict: OperationCostVerdict,
    /// Why the work was denied: `storage_quota_exceeded`, `feature_not_on_plan`, `provider_budget_exhausted`, `allowance_exceeded`, `overage_limit_reached` or `overage_budget_exceeded`. Null unless `verdict` is `denied`.
    pub reason: Option<String>,
    /// The quantities in `meters` priced at overage rates, in whole cents, or null when none of the meters has a price yet. It prices the whole quantity, not only the part past the Plan, and is an estimate; the invoice sets the final amount.
    pub estimated_cost: Option<i64>,
}

impl FromWire for OperationCost {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            meters: wire::req(o, "meters")?,
            would_incur_overage: wire::req(o, "would_incur_overage")?,
            would_cross_budget: wire::req(o, "would_cross_budget")?,
            verdict: wire::req(o, "verdict")?,
            reason: wire::opt(o, "reason")?,
            estimated_cost: wire::opt(o, "estimated_cost")?,
        })
    }
}

/// Operation cost meter.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct OperationCostMeter {
    /// The usage Meter, such as `processing_seconds`, `storage_bytes` or `caption_translations`.
    pub meter: String,
    /// How much of the Meter the work uses, counted in `unit`. On a finished Operation it is what was recorded, not an estimate.
    pub estimated_quantity: i64,
    /// What `estimated_quantity` counts, which depends on the Meter: `seconds` for `processing_seconds`, `bytes` for `storage_bytes`, and `count` for `caption_translations`.
    pub unit: String,
}

impl FromWire for OperationCostMeter {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            meter: wire::req(o, "meter")?,
            estimated_quantity: wire::req(o, "estimated_quantity")?,
            unit: wire::req(o, "unit")?,
        })
    }
}

/// Why the Operation failed, or null unless it has.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct OperationError {
    /// `rejected` when Lakeview turned the Source down, for example for running longer than the Plan allows. `capacity` when the work did not fit the box it ran on, for example because it ran out of memory or time. `deterministic` when the Source is broken, so a retry would fail the same way. Null when the failure was not classified.
    pub class: Option<String>,
    /// With `class` `rejected`, why the Source was turned down: `plan_duration_exceeded`, `plan_frame_rate_exceeded`, `platform_ceiling_exceeded`, `capacity_retries_exhausted` or `scratch_requirement_exceeded`. Otherwise what failed, such as `ffmpeg-exit`, `memory-cap`, `wall-timeout`, `stalled` (processing stopped making progress and was ended) or `source-truncated` (the file ends before its full length; upload the complete file again). Null when no reason was recorded.
    pub reason: Option<String>,
    /// A short explanation for the customer. An interrupted encode can have a message even when class and reason are null.
    pub message: Option<String>,
}

impl FromWire for OperationError {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { class: wire::opt(o, "class")?, reason: wire::opt(o, "reason")?, message: wire::opt(o, "message")? })
    }
}

/// How far the work has got, overall and for each stage.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct OperationProgress {
    /// The overall progress from 0 to 100: the average of the stage percentages, rounded. 0 until the stages are known.
    pub percentage: i64,
    /// Each stage of the work by name, such as `rendition_720p` or `poster`, with its status and percentage. An empty object until the stages are known.
    pub stages: std::collections::BTreeMap<String, OperationProgressStagesValue>,
}

impl FromWire for OperationProgress {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { percentage: wire::req(o, "percentage")?, stages: wire::req(o, "stages")? })
    }
}

/// Operation progress stages value.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct OperationProgressStagesValue {
    /// Where the stage stands: `queued`, `running`, `completed` or `failed`.
    pub status: String,
    /// How far the stage has got, from 0 to 100. When the worker sends no live figure, for example after the work has finished, it is 100 for a completed stage and 0 for any other.
    pub percentage: i64,
}

impl FromWire for OperationProgressStagesValue {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { status: wire::req(o, "status")?, percentage: wire::req(o, "percentage")? })
    }
}

/// What the work produced, or null until the Operation has succeeded.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct OperationResult {
    /// Whether some stages did not complete. They are listed in `stages.incomplete`.
    pub partial: bool,
    /// The stages the work ran, split into those that completed and those that did not.
    pub stages: OperationResultStages,
    /// How many Renditions the Video has now, counting any from earlier processing, not only the ones this work made.
    pub renditions: i64,
    /// How many Assets the Video has now, such as posters, storyboards, captions and transcripts, counting any from earlier work. It also counts internal working files and Assets still being made, so it can be more than the Video's Asset list shows.
    pub assets: i64,
}

impl FromWire for OperationResult {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            partial: wire::req(o, "partial")?,
            stages: wire::req(o, "stages")?,
            renditions: wire::req(o, "renditions")?,
            assets: wire::req(o, "assets")?,
        })
    }
}

/// The stages the work ran, split into those that completed and those that did not.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct OperationResultStages {
    /// The names of the stages that completed.
    pub completed: Vec<String>,
    /// The names of the stages that did not complete, for example because they failed.
    pub incomplete: Vec<String>,
}

impl FromWire for OperationResultStages {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { completed: wire::req(o, "completed")?, incomplete: wire::req(o, "incomplete")? })
    }
}

/// Playback.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Playback {
    /// The id.
    pub id: String,
    /// Whether the Video can play now. While it is false, the playlist URL is null.
    pub playable: bool,
    /// The HLS playlist to give your player. Null while the Video can't play.
    pub playlist_url: Option<crate::Secret>,
    /// A WebVTT file of preview thumbnails for the seek bar, or null if the Video has none.
    pub storyboard_url: Option<crate::Secret>,
    /// The Video's chapters as WebVTT, or null if it has none.
    pub chapters_url: Option<crate::Secret>,
    /// The same chapters as JSON, or null if the Video has none.
    pub chapters_json_url: Option<crate::Secret>,
    /// One WebVTT Caption file per language.
    pub captions: Vec<PlaybackCaption>,
    /// The Video's Audio Tracks. The one with `is_default` plays first.
    pub audio_tracks: Vec<PlaybackAudioTrack>,
    /// The Playback Token in all of the URLs above. It expires after 20 minutes by default, so ask
    /// for playback again to get fresh URLs.
    pub token: crate::Secret,
}

impl FromWire for Playback {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            playable: wire::req(a, "playable")?,
            playlist_url: wire::opt(a, "playlist_url")?,
            storyboard_url: wire::opt(a, "storyboard_url")?,
            chapters_url: wire::opt(a, "chapters_url")?,
            chapters_json_url: wire::opt(a, "chapters_json_url")?,
            captions: wire::req(a, "captions")?,
            audio_tracks: wire::req(a, "audio_tracks")?,
            token: wire::req(a, "token")?,
        })
    }
}

/// Playback audio track.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PlaybackAudioTrack {
    /// The Audio Track's id.
    pub id: String,
    /// The track's number within the Video. For a track that came in the Source file it is the stream's index there; an uploaded track takes the lowest number no track uses yet.
    pub key: String,
    /// The name shown in the player's audio menu, or null if none was given.
    pub label: Option<String>,
    /// The track's language, such as `en`, or null if it is unknown.
    pub language: Option<String>,
    /// Whether this is the Video's primary Audio Track, the one the player starts with.
    pub is_default: bool,
}

impl FromWire for PlaybackAudioTrack {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            id: wire::req(o, "id")?,
            key: wire::req(o, "key")?,
            label: wire::opt(o, "label")?,
            language: wire::opt(o, "language")?,
            is_default: wire::req(o, "is_default")?,
        })
    }
}

/// Playback caption.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PlaybackCaption {
    /// The Caption's language code.
    pub language: String,
    /// The language's name in English, for the player's captions menu. It is the language code when the code has no known name.
    pub label: String,
    /// The WebVTT file. It carries the same Playback Token as the other URLs, so it expires with them.
    pub url: crate::Secret,
}

impl FromWire for PlaybackCaption {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { language: wire::req(o, "language")?, label: wire::req(o, "label")?, url: wire::req(o, "url")? })
    }
}

/// Processing job.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ProcessingJob {
    /// The id.
    pub id: String,
    /// What the job does: `media.transcode_hls` encodes the Source into Renditions and
    /// Assets, `media.extract_audio` prepares an audio track for transcription, and
    /// `media.encode_audio_track` encodes an uploaded Audio Track.
    pub kind: ProcessingJobKind,
    /// Where the job is: `queued`, `processing`, `completed`, `partial` (finished, but some
    /// stages failed), `failed`, `cancelled`, or `rejected` (the Source broke a Plan limit, so
    /// encoding never ran).
    pub status: ProcessingJobStatus,
    /// Each stage the job runs, mapped to that stage's status: `queued`, `running`,
    /// `completed` or `failed`. A transcode's stages are its Renditions (such as
    /// `rendition_1080p`), `poster`, `thumbnail` and `storyboard`. An audio job has one stage
    /// for its track.
    pub stages: std::collections::BTreeMap<String, String>,
}

impl FromWire for ProcessingJob {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            kind: wire::req(a, "kind")?,
            status: wire::req(a, "status")?,
            stages: wire::req(a, "stages")?,
        })
    }
}

/// Public link.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PublicLink {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The link anyone can watch the Video with, on the viewing address. It stays the same
    /// until the public link is turned off.
    pub url: String,
    /// When someone last started playback through the link, or null if nobody has yet.
    pub last_accessed_at: Option<String>,
    /// When the public link was turned on.
    pub created_at: String,
}

impl FromWire for PublicLink {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            url: wire::req(a, "url")?,
            last_accessed_at: wire::opt(a, "last_accessed_at")?,
            created_at: wire::req(a, "created_at")?,
        })
    }
}

/// Rendition.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Rendition {
    /// The id.
    pub id: String,
    /// Whether this Rendition carries video or audio only.
    pub kind: RenditionKind,
    /// The height of a video Rendition as a label. Null for an audio Rendition.
    pub resolution_label: Option<String>,
    /// The bitrate, in bits per second.
    pub bitrate: Option<i64>,
    /// `pending` while the Rendition is encoded, `ready` once it can play, `failed` if
    /// encoding it failed.
    pub status: RenditionStatus,
}

impl FromWire for Rendition {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            kind: wire::req(a, "kind")?,
            resolution_label: wire::opt(a, "resolution_label")?,
            bitrate: wire::opt(a, "bitrate")?,
            status: wire::req(a, "status")?,
        })
    }
}

/// Restream destination.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RestreamDestination {
    /// The id.
    pub id: String,
    /// The name the host gave the destination.
    pub label: String,
    /// The platform: `linkedin`, `youtube`, `facebook` or `other`.
    pub platform: RestreamDestinationPlatform,
    /// The platform's ingest address.
    pub url: String,
    /// `idle` (not pushing), `pushing` (the feed reaches the platform) or `failing` (the
    /// push keeps failing and is retried until the stream ends). A move to `failing` sends
    /// `livestream.restream_failed`, and a move from `failing` back to `pushing` sends
    /// `livestream.restream_recovered`, with this destination's id and the reason in
    /// `meta`. Every destination goes back to `idle` when the stream ends.
    pub state: RestreamDestinationState,
    /// Whether the current settings are pending, applied or refused.
    /// After the stream ends, this is the last recorded delivery state.
    /// Pending means Lakeview received no confirmation or refusal and will
    /// make no further attempts.
    pub delivery: RestreamDestinationDelivery,
    /// For `too_many_destinations`, at most five destinations can be on at once.
    /// Remove another one and Lakeview sends these settings again.
    /// For `stale`, change this destination or remove it and add it again.
    /// Null with `delivery: refused` means Lakeview cannot name the reason.
    /// Also null when delivery is pending or applied.
    pub delivery_refusal: Option<RestreamDestinationDeliveryRefusal>,
    /// Why the last push failed, or null.
    pub failure_reason: Option<String>,
    /// When `state` last changed.
    pub state_changed_at: String,
}

impl FromWire for RestreamDestination {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            label: wire::req(a, "label")?,
            platform: wire::req(a, "platform")?,
            url: wire::req(a, "url")?,
            state: wire::req(a, "state")?,
            delivery: wire::req(a, "delivery")?,
            delivery_refusal: wire::opt(a, "delivery_refusal")?,
            failure_reason: wire::opt(a, "failure_reason")?,
            state_changed_at: wire::req(a, "state_changed_at")?,
        })
    }
}

/// Screening.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Screening {
    /// The id.
    pub id: String,
    /// The Screening's name, shown on its page and embed.
    pub title: String,
    /// The words shown where a live stream shows its LIVE pill, or null for "Pre-recorded".
    pub label: Option<String>,
    /// `scheduled` before `starts_at`, `playing` from then, `ended` once a Screening that does
    /// not loop has played its last Video or once every Video in its list is deleted, `cancelled`
    /// once cancelled.
    pub status: ScreeningStatus,
    /// When the first Video starts, in UTC.
    pub starts_at: String,
    /// When the Screening ended, or null.
    pub ended_at: Option<String>,
    /// True for a 24/7 channel, which starts its list again after its last Video.
    pub loops: bool,
    /// The Videos the Screening plays, in order, each with the duration the clock uses.
    /// A Video that cannot play now (deleted, taken down, not ready) is left out. Empty when
    /// none can play.
    pub items: Vec<ScreeningItem>,
    /// False for a playlist, which each viewer plays from its first Video, with no clock. A
    /// playlist is `playing` from the moment it is made, until it is cancelled.
    pub clock: bool,
}

impl FromWire for Screening {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            title: wire::req(a, "title")?,
            label: wire::opt(a, "label")?,
            status: wire::req(a, "status")?,
            starts_at: wire::req(a, "starts_at")?,
            ended_at: wire::opt(a, "ended_at")?,
            loops: wire::req(a, "loops")?,
            items: wire::req(a, "items")?,
            clock: wire::req(a, "clock")?,
        })
    }
}

/// Screening item.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ScreeningItem {
    /// `video_id`
    pub video_id: String,
    /// `duration_ms`
    pub duration_ms: i64,
}

impl FromWire for ScreeningItem {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { video_id: wire::req(o, "video_id")?, duration_ms: wire::req(o, "duration_ms")? })
    }
}

/// Screening playback.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ScreeningPlayback {
    /// The id.
    pub id: String,
    /// The Screening's id, sent as `screening` in the pass request.
    pub screening_id: String,
    /// The Stream Worker's pass address on the viewing domain. A player POSTs
    /// `{"screening": "\<screening_id>"}` to it, with an optional `viewer_ref`.
    pub pass_url: String,
}

impl FromWire for ScreeningPlayback {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            screening_id: wire::req(a, "screening_id")?,
            pass_url: wire::req(a, "pass_url")?,
        })
    }
}

/// Search.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Search {
    /// The id.
    pub id: String,
    /// `available` when the search ran. `unavailable` when nothing in the search scope
    /// has been indexed yet, so there are no moments; try again once the Videos have
    /// finished processing.
    pub index_status: SearchIndexStatus,
    /// Whether this search went past your Plan's semantic search Allowance and is billed
    /// as overage. Always false when `index_status` is `unavailable`.
    pub overage: bool,
    /// The matching moments, best match first. Empty when nothing matches or
    /// `index_status` is `unavailable`.
    pub moments: Vec<SearchMoment>,
}

impl FromWire for Search {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            index_status: wire::req(a, "index_status")?,
            overage: wire::req(a, "overage")?,
            moments: wire::req(a, "moments")?,
        })
    }
}

/// Search moment.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SearchMoment {
    /// The Video the moment is in.
    pub video_id: String,
    /// That Video's title.
    pub video_title: String,
    /// The Audio Track whose transcript matched, or null when the match is not tied to one track.
    pub audio_track_id: Option<String>,
    /// That Audio Track's label, or null if it has none.
    pub track_label: Option<String>,
    /// The language of the matched text, such as `en`, or null if it is unknown.
    pub language: Option<String>,
    /// Where the moment starts in the Video, in seconds.
    pub start_seconds: f64,
    /// Where the moment ends in the Video, in seconds.
    pub end_seconds: f64,
    /// The transcript text of the moment.
    pub text: String,
    /// How well the moment matches, from 0 to 1. Higher is better.
    pub score: f64,
    /// A link that opens the Video in the dashboard at the moment's start.
    pub deep_link: String,
}

impl FromWire for SearchMoment {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            video_id: wire::req(o, "video_id")?,
            video_title: wire::req(o, "video_title")?,
            audio_track_id: wire::opt(o, "audio_track_id")?,
            track_label: wire::opt(o, "track_label")?,
            language: wire::opt(o, "language")?,
            start_seconds: wire::req(o, "start_seconds")?,
            end_seconds: wire::req(o, "end_seconds")?,
            text: wire::req(o, "text")?,
            score: wire::req(o, "score")?,
            deep_link: wire::req(o, "deep_link")?,
        })
    }
}

/// Storage sync status.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StorageSyncStatus {
    /// The id.
    pub id: String,
    /// The storage in use according to the running storage counter, in bytes.
    pub level_bytes: i64,
    /// The storage in use according to the usage ledger, in bytes. The ledger is the source of
    /// truth.
    pub ledger_bytes: i64,
    /// `ledger_bytes` minus `level_bytes`. Zero when the two agree. A daily job corrects any
    /// drift.
    pub drift_bytes: i64,
    /// Whether the counter matches the ledger, which is when `drift_bytes` is zero.
    pub in_sync: bool,
    /// When the counter was last updated, as an ISO 8601 date, or null when you have
    /// no storage counter yet.
    pub synced_at: Option<String>,
}

impl FromWire for StorageSyncStatus {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            level_bytes: wire::req(a, "level_bytes")?,
            ledger_bytes: wire::req(a, "ledger_bytes")?,
            drift_bytes: wire::req(a, "drift_bytes")?,
            in_sync: wire::req(a, "in_sync")?,
            synced_at: wire::opt(a, "synced_at")?,
        })
    }
}

/// Studio guest link.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StudioGuestLink {
    /// The id.
    pub id: String,
    /// The address to send the guest. It opens in a browser with no account and lets the guest join backstage.
    pub url: crate::Secret,
    /// When the link stops working: a day after the event's start, or a day after the link was made when that is later. Moving the event moves this too.
    pub expires_at: Option<String>,
}

impl FromWire for StudioGuestLink {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self { id: wire::resource_id(o)?, url: wire::req(a, "url")?, expires_at: wire::opt(a, "expires_at")? })
    }
}

/// Tag.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Tag {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The tag in its cleaned form: lowercase, with words joined by hyphens. Pass it to
    /// `filter\[tags\]` on the video list.
    pub name: String,
}

impl FromWire for Tag {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            name: wire::req(a, "name")?,
        })
    }
}

/// Team embed origins.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TeamEmbedOrigins {
    /// The id.
    pub id: String,
    /// The sites allowed to embed your Videos, as origins (scheme, host and an optional
    /// port, with no path), newest first. A Video with its own list uses that list instead.
    pub origins: Vec<String>,
}

impl FromWire for TeamEmbedOrigins {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self { id: wire::resource_id(o)?, origins: wire::req(a, "origins")? })
    }
}

/// Team overage budget.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TeamOverageBudget {
    /// The id.
    pub id: String,
    /// The monthly overage budget, in whole cents, or null if none is set.
    pub budget_cents: Option<i64>,
    /// The Overage expected by the end of the billing period, in whole cents.
    pub projected_overage_cents: i64,
    /// What is left of the budget after the projected Overage, in whole cents and never below
    /// zero, or null if no budget is set.
    pub headroom_cents: Option<i64>,
    /// How close the projected Overage is to the budget: `under`, then `warn` at 75%,
    /// `critical` at 90% and `paused` at 100%. While `paused`, work that would add more
    /// Overage is not started. `off` when no budget is set.
    pub state: TeamOverageBudgetState,
}

impl FromWire for TeamOverageBudget {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            budget_cents: wire::opt(a, "budget_cents")?,
            projected_overage_cents: wire::req(a, "projected_overage_cents")?,
            headroom_cents: wire::opt(a, "headroom_cents")?,
            state: wire::req(a, "state")?,
        })
    }
}

/// Team usage.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TeamUsage {
    /// The id.
    pub id: String,
    /// Usage so far this billing period, one entry per Meter. `used` and `cap` are in the
    /// Meter's own `unit`: `bytes` for storage, `seconds` for processing, and
    /// `centi-weighted-minutes` for live streaming, which is hundredths of a connected minute,
    /// so 1000 is 10 minutes of live, whatever kind of stream. A null
    /// `cap` means unlimited. `projected` estimates `used` at the end of the period, and is null for
    /// storage and while nothing has been used. `projected_overage` is true when that
    /// estimate goes past `cap`.
    pub meters: Vec<TeamUsageMeter>,
    /// Whether your Plan includes each gated feature, so you can tell ahead of time
    /// whether a call would fail with a 402 `feature_not_on_plan`. The one gated
    /// feature is `live_streaming`.
    pub entitlements: TeamUsageEntitlements,
    /// The monthly overage budget, in whole cents. `budget_cents` is the budget,
    /// or null if none is set. `projected_overage_cents` is the Overage expected by the
    /// end of the period and `headroom_cents` what is left of the budget after it. `state`
    /// is `off` with no budget. Otherwise it moves from `under` to `warn`, `critical` and
    /// `paused` as the projected Overage reaches 75%, 90% and 100% of the budget. While
    /// `paused`, work that would add more Overage is not started.
    pub budget: TeamUsageBudget,
    /// The Live plan's levels, or null on a plan without webinars. `guests_on_stage` is how
    /// many guests can be on a Studio Stage at once. `room_level` is how many people can be
    /// in a webinar's room at once before Lakeview gets in touch; nobody is turned away.
    /// `webinar_emails` counts the registration confirmations and reminders sent this
    /// calendar month (`month`, as YYYY-MM) against the plan's monthly `level`; none are
    /// held back past it. A null level means the plan sets none. Studio hours are the
    /// `studio_seconds` line in `meters`.
    pub live: Option<TeamUsageLive>,
}

impl FromWire for TeamUsage {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            meters: wire::req(a, "meters")?,
            entitlements: wire::req(a, "entitlements")?,
            budget: wire::req(a, "budget")?,
            live: wire::opt(a, "live")?,
        })
    }
}

/// The monthly overage budget, in whole cents. `budget_cents` is the budget,
/// or null if none is set. `projected_overage_cents` is the Overage expected by the
/// end of the period and `headroom_cents` what is left of the budget after it. `state`
/// is `off` with no budget. Otherwise it moves from `under` to `warn`, `critical` and
/// `paused` as the projected Overage reaches 75%, 90% and 100% of the budget. While
/// `paused`, work that would add more Overage is not started.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TeamUsageBudget {
    /// The monthly overage budget, in whole cents, or null if none is set.
    pub budget_cents: Option<i64>,
    /// The Overage expected by the end of the billing period, in whole cents.
    pub projected_overage_cents: i64,
    /// What is left of the budget after the projected Overage, in whole cents and never below
    /// zero, or null if no budget is set.
    pub headroom_cents: Option<i64>,
    /// How close the projected Overage is to the budget: `under`, then `warn` at 75%,
    /// `critical` at 90% and `paused` at 100%. While `paused`, work that would add more
    /// Overage is not started. `off` when no budget is set.
    pub state: TeamUsageBudgetState,
}

impl FromWire for TeamUsageBudget {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            budget_cents: wire::opt(o, "budget_cents")?,
            projected_overage_cents: wire::req(o, "projected_overage_cents")?,
            headroom_cents: wire::opt(o, "headroom_cents")?,
            state: wire::req(o, "state")?,
        })
    }
}

/// Whether your Plan includes each gated feature, so you can tell ahead of time
/// whether a call would fail with a 402 `feature_not_on_plan`. The one gated
/// feature is `live_streaming`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TeamUsageEntitlements {
    /// Whether your Plan includes live streaming. When false, creating a Live Stream fails
    /// with a 402 `feature_not_on_plan`.
    pub live_streaming: bool,
}

impl FromWire for TeamUsageEntitlements {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { live_streaming: wire::req(o, "live_streaming")? })
    }
}

/// The Live plan's levels, or null on a plan without webinars. `guests_on_stage` is how
/// many guests can be on a Studio Stage at once. `room_level` is how many people can be
/// in a webinar's room at once before Lakeview gets in touch; nobody is turned away.
/// `webinar_emails` counts the registration confirmations and reminders sent this
/// calendar month (`month`, as YYYY-MM) against the plan's monthly `level`; none are
/// held back past it. A null level means the plan sets none. Studio hours are the
/// `studio_seconds` line in `meters`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TeamUsageLive {
    /// How many guests can be on a Studio Stage at once, or null for no limit.
    pub guests_on_stage: Option<i64>,
    /// How many people can be in a webinar's room at once before Lakeview gets in touch,
    /// or null when the plan sets no level. Nobody is turned away.
    pub room_level: Option<i64>,
    /// The webinar emails (registration confirmations and reminders) sent this calendar
    /// month, against the plan's monthly level. None are held back past it.
    pub webinar_emails: TeamUsageLiveWebinarEmails,
}

impl FromWire for TeamUsageLive {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            guests_on_stage: wire::opt(o, "guests_on_stage")?,
            room_level: wire::opt(o, "room_level")?,
            webinar_emails: wire::req(o, "webinar_emails")?,
        })
    }
}

/// The webinar emails (registration confirmations and reminders) sent this calendar
/// month, against the plan's monthly level. None are held back past it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TeamUsageLiveWebinarEmails {
    /// The calendar month counted, as YYYY-MM.
    pub month: String,
    /// Webinar emails sent this month.
    pub sent: i64,
    /// The plan's monthly webinar email level, or null when the plan sets none.
    pub level: Option<i64>,
}

impl FromWire for TeamUsageLiveWebinarEmails {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { month: wire::req(o, "month")?, sent: wire::req(o, "sent")?, level: wire::opt(o, "level")? })
    }
}

/// Team usage meter.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TeamUsageMeter {
    /// The Meter's name in words, as the dashboard shows it.
    pub label: String,
    /// The Meter: `storage_bytes`, `processing_seconds`, `semantic_queries`, `live_transcode_minutes` when your Plan includes live streaming, `studio_seconds` (Studio time, which also counts in live streaming) when it does too, or `delivery_bytes`, the video sent to your viewers this billing period, which no Plan limits.
    pub meter: String,
    /// The unit of `used` and `cap`: `bytes`, `seconds`, `count`, or `centi-weighted-minutes` for live streaming, which is hundredths of a connected minute, so 1000 is 10 minutes of live, whatever kind of stream.
    pub unit: String,
    /// How much has been used this billing period, in the Meter's unit. For storage it is what you store now.
    pub used: i64,
    /// How much your Plan includes, in the Meter's unit, or null when it is unlimited.
    pub cap: Option<i64>,
    /// Whether your Plan sets no cap on the Meter. True exactly when `cap` is null.
    pub unlimited: bool,
    /// An estimate of `used` at the end of the billing period, from the rate so far. Null for storage and while nothing has been used.
    pub projected: Option<i64>,
    /// Whether `projected` goes past `cap`. Always false when either is null.
    pub projected_overage: bool,
}

impl FromWire for TeamUsageMeter {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            label: wire::req(o, "label")?,
            meter: wire::req(o, "meter")?,
            unit: wire::req(o, "unit")?,
            used: wire::req(o, "used")?,
            cap: wire::opt(o, "cap")?,
            unlimited: wire::req(o, "unlimited")?,
            projected: wire::opt(o, "projected")?,
            projected_overage: wire::req(o, "projected_overage")?,
        })
    }
}

/// Test account.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TestAccount {
    /// The id.
    pub id: String,
    /// The API token for the test account. Send it as `Authorization: Bearer \<token>`.
    /// It is shown once and stops working when the account expires.
    pub token: crate::Secret,
    /// When the account is deleted with everything in it, unless a person keeps it first.
    pub expires_at: String,
    /// Give this link to the person you work for. Opening it before `expires_at` and
    /// signing up or in keeps the account as a Team on the Free plan, Videos and token
    /// included.
    pub claim_url: crate::Secret,
    /// The MCP server's address. The token works there too.
    pub mcp_url: String,
    /// A ready command that adds the MCP server to Claude Code with this token.
    pub claude_mcp_add: crate::Secret,
}

impl FromWire for TestAccount {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            token: wire::req(a, "token")?,
            expires_at: wire::req(a, "expires_at")?,
            claim_url: wire::req(a, "claim_url")?,
            mcp_url: wire::req(a, "mcp_url")?,
            claude_mcp_add: wire::req(a, "claude_mcp_add")?,
        })
    }
}

/// Transcript.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Transcript {
    /// The id.
    pub id: String,
    /// The language that was spoken, as a language code.
    pub language: String,
    /// Counts the times the Transcript was written. Send it back with a correction.
    pub version: i64,
    /// Whether a correction also changes the captions of this language. False when a
    /// person uploaded, corrected or removed those captions: they then stay as they are.
    pub rebuilds_captions: bool,
    /// The segments in time order, with times in seconds. `speaker` is the label from
    /// the transcription and `speaker_name` is how a person reads it; both are null
    /// when the Transcript has no speakers.
    pub segments: Vec<TranscriptSegment>,
}

impl FromWire for Transcript {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            language: wire::req(a, "language")?,
            version: wire::req(a, "version")?,
            rebuilds_captions: wire::req(a, "rebuilds_captions")?,
            segments: wire::req(a, "segments")?,
        })
    }
}

/// Transcript export.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TranscriptExport {
    /// The id.
    pub id: String,
    /// The file format of `content`.
    pub format: TranscriptFormat,
    /// A file name to save the content under.
    pub filename: String,
    /// The whole file, as text.
    pub content: String,
}

impl FromWire for TranscriptExport {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            format: wire::req(a, "format")?,
            filename: wire::req(a, "filename")?,
            content: wire::req(a, "content")?,
        })
    }
}

/// Transcript segment.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TranscriptSegment {
    /// `id`
    pub id: String,
    /// `start`
    pub start: f64,
    /// `end`
    pub end: f64,
    /// `text`
    pub text: String,
    /// `speaker`
    pub speaker: Option<String>,
    /// `speaker_name`
    pub speaker_name: Option<String>,
}

impl FromWire for TranscriptSegment {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            id: wire::req(o, "id")?,
            start: wire::req(o, "start")?,
            end: wire::req(o, "end")?,
            text: wire::req(o, "text")?,
            speaker: wire::opt(o, "speaker")?,
            speaker_name: wire::opt(o, "speaker_name")?,
        })
    }
}

/// Upload session.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UploadSession {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The name of the file being uploaded, as you gave it.
    pub file_name: String,
    /// The media type of the file being uploaded.
    pub content_type: String,
    /// The size of the whole file in bytes.
    pub file_size: i64,
    /// The size of each part in bytes. The last part may be smaller.
    pub part_size: i64,
    /// How many parts the file is split into.
    pub total_parts: i64,
    /// `uploading` while parts can be sent, `finalizing` while the parts are joined, then
    /// `completed`, or `failed` or `cancelled`.
    pub status: UploadSessionStatus,
    /// The Video this upload belongs to. For a new Video it is null until the upload is
    /// finalized.
    pub video_id: Option<String>,
    /// `video` for a new Video, `replace_source` for a new Source on an existing Video,
    /// or `audio_track` for an extra Audio Track.
    pub purpose: UploadSessionPurpose,
    /// The Video for a new Source or Audio Track. Null for a `video` upload.
    pub target_video_id: Option<String>,
    /// Where to send each part that is not stored yet: `PUT` the part's bytes to its `url`
    /// and keep the `ETag` header of the answer for the finalize call. Set only on the
    /// answers that start or resume an upload; null everywhere else, including webhooks.
    pub presigned_urls: Option<Vec<UploadSessionPresignedUrl>>,
    /// The parts storage already holds, each with its `etag`. Empty on a new upload; a
    /// resume lists what was sent before the upload was interrupted. Set only on the
    /// answers that start or resume an upload; null everywhere else, including webhooks.
    pub completed_parts: Option<Vec<UploadSessionCompletedPart>>,
    /// When the Upload Session was started.
    pub created_at: String,
    /// When the Upload Session last changed.
    pub updated_at: String,
}

impl FromWire for UploadSession {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            file_name: wire::req(a, "file_name")?,
            content_type: wire::req(a, "content_type")?,
            file_size: wire::req(a, "file_size")?,
            part_size: wire::req(a, "part_size")?,
            total_parts: wire::req(a, "total_parts")?,
            status: wire::req(a, "status")?,
            video_id: wire::opt(a, "video_id")?,
            purpose: wire::req(a, "purpose")?,
            target_video_id: wire::opt(a, "target_video_id")?,
            presigned_urls: wire::opt(a, "presigned_urls")?,
            completed_parts: wire::opt(a, "completed_parts")?,
            created_at: wire::req(a, "created_at")?,
            updated_at: wire::req(a, "updated_at")?,
        })
    }
}

/// Upload session completed part.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UploadSessionCompletedPart {
    /// The number of a part storage already holds.
    pub part_number: i64,
    /// The `ETag` storage gave that part. Send it back in the finalize call.
    pub etag: String,
}

impl FromWire for UploadSessionCompletedPart {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { part_number: wire::req(o, "part_number")?, etag: wire::req(o, "etag")? })
    }
}

/// Upload session presigned url.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UploadSessionPresignedUrl {
    /// Which part of the file to send to this URL, starting at 1.
    pub part_number: i64,
    /// The presigned URL to `PUT` the part's bytes to.
    pub url: crate::PresignedUrl,
}

impl FromWire for UploadSessionPresignedUrl {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { part_number: wire::req(o, "part_number")?, url: wire::req(o, "url")? })
    }
}

/// Video.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Video {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The Video's title.
    pub title: String,
    /// A longer description of the Video, or null if none was given.
    pub description: Option<String>,
    /// The Video's tags in the form Lakeview saved them: lowercase words joined by
    /// hyphens, so "Product Demo" becomes `product-demo`. Sorted by name, and an empty
    /// list when the Video has none.
    pub tags: Vec<String>,
    /// The Video's custom field values, by field key. An empty object when it has none. The
    /// fields come from its field schema.
    pub custom_fields: serde_json::Map<String, serde_json::Value>,
    /// The id of the field schema the custom fields follow, or null when your Team has no
    /// field schemas. `GET /v1/field-schemas` lists the schemas.
    pub field_schema_id: Option<String>,
    /// The keys of the custom fields whose value does not fit the field schema: a required
    /// field with no value, or a value kept from before the schema changed. Empty when
    /// every field fits.
    pub not_matching_fields: Vec<String>,
    /// Where the Video is in its life: `pending`, `uploading`, `processing`, `ready` to
    /// play, `failed` in processing, `rejected` for breaking a plan or platform limit,
    /// `cancelled`, or `archived`. A Video stays `processing` until its playlists are
    /// published, a few seconds after its last processing step, while `processing_status`
    /// may already say `completed`.
    pub status: VideoStatus,
    /// How the Video's Source arrived: `uploaded` by you, `imported` from another
    /// platform, or `live` when it is the recording of a Live Stream.
    pub origin: VideoOrigin,
    /// The Live Stream this Video is the recording of, or null when the Video was
    /// uploaded or imported. The Live Stream names this Video as its `video_id`.
    pub live_stream_id: Option<String>,
    /// When the Video was archived. Set only while the status is `archived`, with
    /// `archived_reason` saying why, and null otherwise. An archived Video can't play
    /// until it is reprocessed.
    pub archived_at: Option<String>,
    /// Why the Video was archived, or null when it isn't archived.
    pub archived_reason: Option<String>,
    /// When the Video's Source was last replaced. Null if the Source has never been
    /// replaced. Use it to split the Video's analytics into before and after the
    /// replacement.
    pub replaced_at: Option<String>,
    /// The shape of the picture, known once the Source has been probed.
    pub orientation: Option<String>,
    /// The length of the Video in whole seconds, or null until it is known.
    pub duration: Option<i64>,
    /// A link to the Video's thumbnail image. Null until it has one, and it may be null
    /// while staff have taken the Video down. Don't keep the link: it can stop working,
    /// within an hour at most, so fetch the Video again for a fresh one. A webhook
    /// delivered late may carry a link that has already stopped working.
    pub thumbnail_url: Option<crate::PresignedUrl>,
    /// The width of the Source in pixels, or null until it is known.
    pub resolution_width: Option<i64>,
    /// The height of the Source in pixels, or null until it is known.
    pub resolution_height: Option<i64>,
    /// The size of the Source file in bytes, or null until it is known.
    pub file_size: Option<i64>,
    /// The media type of the Source file, or null until it is known.
    pub mime_type: Option<String>,
    /// The Folder the Video is filed in, or null at the top level of the library.
    pub folder_id: Option<String>,
    /// The status of the newest Processing Job, excluding renditions-only re-encodes.
    /// Null if there are no such jobs.
    pub processing_status: Option<String>,
    /// Stage statuses keyed by name, from the latest transcode and all jobs that follow it.
    /// If there is no transcode, includes all jobs. Renditions-only re-encodes are excluded.
    /// If several jobs report the same stage, the newest one wins. Returns null when no
    /// jobs qualify and an empty object when the jobs have no stages.
    pub processing_stages: Option<std::collections::BTreeMap<String, String>>,
    /// Whether the Video gives its `search_markup`, so search engines can find it on the
    /// pages that embed it. Off until the owner or an admin turns it on.
    pub search_listing: bool,
    /// What a page that embeds the Video prints so a search engine can list it, or null
    /// when `search_listing` is off, when the Video can't play, when it is the Replay of
    /// an embed-only Event, and when it is deleted, taken down or archived.
    /// `video_object` is a schema.org `VideoObject`: print it in the page as JSON-LD, with
    /// each `\<` written as `\u003c`. Its `contentUrl` is the Video's Search file
    /// address, which only Google's crawler can fetch. `key_moments` lists the Video's
    /// Chapters in seconds, and is empty for a Video under 30 seconds, with no Chapters,
    /// or with two Chapters that start at the same second. Add each key moment to the
    /// `VideoObject` as a `Clip` in `hasPart`, with the address of your page and the time
    /// in it.
    pub search_markup: Option<VideoSearchMarkup>,
    /// When the Video was created.
    pub created_at: String,
    /// When the Video was last changed.
    pub updated_at: String,
    /// Filled from the answer's `included` resources, when the API sends them.
    pub renditions: Vec<Rendition>,
    /// Filled from the answer's `included` resources, when the API sends them.
    pub assets: Vec<Asset>,
    /// The Video's audio tracks, each with whether it can play.
    pub audio_tracks: Vec<AudioTrack>,
    /// Filled from the answer's `included` resources, when the API sends them.
    pub latest_processing_job: Option<Box<ProcessingJob>>,
    /// The Folder the Video is filed in.
    pub folder: Option<Box<Folder>>,
    /// The actions you can run on this Video in its current state, each named by the `name` of an action from `GET /v1/capabilities`. The list checks the Video and your role in the Team. It does not check your token's abilities or the Plan's features; the capabilities list does that.
    pub available_actions: Vec<String>,
}

impl FromWire for Video {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let m = wire::own_meta(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            title: wire::req(a, "title")?,
            description: wire::opt(a, "description")?,
            tags: wire::req(a, "tags")?,
            custom_fields: wire::req(a, "custom_fields")?,
            field_schema_id: wire::opt(a, "field_schema_id")?,
            not_matching_fields: wire::req(a, "not_matching_fields")?,
            status: wire::req(a, "status")?,
            origin: wire::req(a, "origin")?,
            live_stream_id: wire::opt(a, "live_stream_id")?,
            archived_at: wire::opt(a, "archived_at")?,
            archived_reason: wire::opt(a, "archived_reason")?,
            replaced_at: wire::opt(a, "replaced_at")?,
            orientation: wire::opt(a, "orientation")?,
            duration: wire::opt(a, "duration")?,
            thumbnail_url: wire::opt(a, "thumbnail_url")?,
            resolution_width: wire::opt(a, "resolution_width")?,
            resolution_height: wire::opt(a, "resolution_height")?,
            file_size: wire::opt(a, "file_size")?,
            mime_type: wire::opt(a, "mime_type")?,
            folder_id: wire::opt(a, "folder_id")?,
            processing_status: wire::opt(a, "processing_status")?,
            processing_stages: wire::opt(a, "processing_stages")?,
            search_listing: wire::req(a, "search_listing")?,
            search_markup: wire::opt(a, "search_markup")?,
            created_at: wire::req(a, "created_at")?,
            updated_at: wire::req(a, "updated_at")?,
            renditions: wire::related_many(o, "renditions", doc)?,
            assets: wire::related_many(o, "assets", doc)?,
            audio_tracks: wire::related_many(o, "audio_tracks", doc)?,
            latest_processing_job: wire::related_one(o, "latest_processing_job", doc)?,
            folder: wire::related_one(o, "folder", doc)?,
            available_actions: wire::req(m, "available_actions")?,
        })
    }
}

/// What a page that embeds the Video prints so a search engine can list it, or null
/// when `search_listing` is off, when the Video can't play, when it is the Replay of
/// an embed-only Event, and when it is deleted, taken down or archived.
/// `video_object` is a schema.org `VideoObject`: print it in the page as JSON-LD, with
/// each `\<` written as `\u003c`. Its `contentUrl` is the Video's Search file
/// address, which only Google's crawler can fetch. `key_moments` lists the Video's
/// Chapters in seconds, and is empty for a Video under 30 seconds, with no Chapters,
/// or with two Chapters that start at the same second. Add each key moment to the
/// `VideoObject` as a `Clip` in `hasPart`, with the address of your page and the time
/// in it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideoSearchMarkup {
    /// A schema.org `VideoObject` for the Video. Print it as JSON-LD, with each `\<` written as `\u003c`.
    pub video_object: VideoSearchMarkupVideoObject,
    /// The Video's Chapters as key moments, in the order they play. Empty for a Video under 30 seconds, with no Chapters, or with two Chapters that start at the same second.
    pub key_moments: Vec<VideoSearchMarkupKeyMoment>,
}

impl FromWire for VideoSearchMarkup {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self { video_object: wire::req(o, "video_object")?, key_moments: wire::req(o, "key_moments")? })
    }
}

/// Video search markup key moment.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideoSearchMarkupKeyMoment {
    /// The Chapter's title.
    pub name: String,
    /// Where the key moment starts, in whole seconds from the start of the Video.
    pub start_offset: i64,
    /// Where the key moment ends: where the next one starts, or the end of the Video for the last one.
    pub end_offset: i64,
}

impl FromWire for VideoSearchMarkupKeyMoment {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            name: wire::req(o, "name")?,
            start_offset: wire::req(o, "start_offset")?,
            end_offset: wire::req(o, "end_offset")?,
        })
    }
}

/// A schema.org `VideoObject` for the Video. Print it as JSON-LD, with each `\<` written as `\u003c`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideoSearchMarkupVideoObject {
    /// Always `https://schema.org`.
    pub context: String,
    /// Always `VideoObject`.
    pub r#type: String,
    /// The Video's title.
    pub name: String,
    /// The Video's description as plain text. Left out when the Video has none.
    pub description: Option<String>,
    /// The Video's poster. Unlike `thumbnail_url`, the address does not expire, so a search engine can keep it.
    pub thumbnail_url: String,
    /// When the Video was added, in ISO 8601 with a time zone.
    pub upload_date: String,
    /// The Video's length in ISO 8601, in whole seconds. Left out until the length is known.
    pub duration: Option<String>,
    /// The Video's embed address, the one the iframe loads.
    pub embed_url: String,
    /// The Video's Search file address, an HLS playlist that Google fetches to show previews and key moments. It never expires. Only Google's crawler can fetch it, and only while the Video is listed; a request that is not from Google gets a 403. What Google fetches counts toward your monthly delivery amount, never as a view.
    pub content_url: String,
}

impl FromWire for VideoSearchMarkupVideoObject {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            context: wire::req(o, "@context")?,
            r#type: wire::req(o, "@type")?,
            name: wire::req(o, "name")?,
            description: wire::opt(o, "description")?,
            thumbnail_url: wire::req(o, "thumbnailUrl")?,
            upload_date: wire::req(o, "uploadDate")?,
            duration: wire::opt(o, "duration")?,
            embed_url: wire::req(o, "embedUrl")?,
            content_url: wire::req(o, "contentUrl")?,
        })
    }
}

/// Video totals.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideoTotals {
    /// The id.
    pub id: String,
    /// Live and on demand together. `viewers` counts a `viewer_ref` that watched both
    /// once. The two percents are over the sessions of both parts; while the live part's
    /// are null they are the on-demand part's alone.
    pub whole: VideoTotalsWhole,
    /// The viewing of the Live Stream the Video was recorded from. `completion_rate` and
    /// `average_percent_watched` are measured against the live's length, so they are null
    /// until the first nightly count after the live has ended. For a Video that was not
    /// recorded from a live the counts are 0 and the two percents are null.
    pub live: VideoTotalsLive,
    /// The viewing of the Video itself. `viewers` is each distinct `viewer_ref` that played
    /// it, plus the anonymous viewers of each day, counted by the edge's daily Viewer
    /// Hash, or one for each Play that has neither. `minutes_watched`
    /// counts a part played again each time. `completion_rate` is the share of sessions
    /// that watched to the end and `average_percent_watched` the mean share of the Video a
    /// session watched, both from 0 to 1.
    pub on_demand: VideoTotalsOnDemand,
}

impl FromWire for VideoTotals {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            whole: wire::req(a, "whole")?,
            live: wire::req(a, "live")?,
            on_demand: wire::req(a, "on_demand")?,
        })
    }
}

/// The viewing of the Live Stream the Video was recorded from. `completion_rate` and
/// `average_percent_watched` are measured against the live's length, so they are null
/// until the first nightly count after the live has ended. For a Video that was not
/// recorded from a live the counts are 0 and the two percents are null.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideoTotalsLive {
    /// `viewers`
    pub viewers: i64,
    /// `plays`
    pub plays: i64,
    /// `minutes_watched`
    pub minutes_watched: f64,
    /// `completion_rate`
    pub completion_rate: Option<f64>,
    /// `average_percent_watched`
    pub average_percent_watched: Option<f64>,
}

impl FromWire for VideoTotalsLive {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            viewers: wire::req(o, "viewers")?,
            plays: wire::req(o, "plays")?,
            minutes_watched: wire::req(o, "minutes_watched")?,
            completion_rate: wire::opt(o, "completion_rate")?,
            average_percent_watched: wire::opt(o, "average_percent_watched")?,
        })
    }
}

/// The viewing of the Video itself. `viewers` is each distinct `viewer_ref` that played
/// it, plus the anonymous viewers of each day, counted by the edge's daily Viewer
/// Hash, or one for each Play that has neither. `minutes_watched`
/// counts a part played again each time. `completion_rate` is the share of sessions
/// that watched to the end and `average_percent_watched` the mean share of the Video a
/// session watched, both from 0 to 1.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideoTotalsOnDemand {
    /// `viewers`
    pub viewers: i64,
    /// `plays`
    pub plays: i64,
    /// `minutes_watched`
    pub minutes_watched: f64,
    /// `completion_rate`
    pub completion_rate: f64,
    /// `average_percent_watched`
    pub average_percent_watched: f64,
}

impl FromWire for VideoTotalsOnDemand {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            viewers: wire::req(o, "viewers")?,
            plays: wire::req(o, "plays")?,
            minutes_watched: wire::req(o, "minutes_watched")?,
            completion_rate: wire::req(o, "completion_rate")?,
            average_percent_watched: wire::req(o, "average_percent_watched")?,
        })
    }
}

/// Live and on demand together. `viewers` counts a `viewer_ref` that watched both
/// once. The two percents are over the sessions of both parts; while the live part's
/// are null they are the on-demand part's alone.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VideoTotalsWhole {
    /// `viewers`
    pub viewers: i64,
    /// `plays`
    pub plays: i64,
    /// `minutes_watched`
    pub minutes_watched: f64,
    /// `completion_rate`
    pub completion_rate: f64,
    /// `average_percent_watched`
    pub average_percent_watched: f64,
}

impl FromWire for VideoTotalsWhole {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            viewers: wire::req(o, "viewers")?,
            plays: wire::req(o, "plays")?,
            minutes_watched: wire::req(o, "minutes_watched")?,
            completion_rate: wire::req(o, "completion_rate")?,
            average_percent_watched: wire::req(o, "average_percent_watched")?,
        })
    }
}

/// Viewer row.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ViewerRow {
    /// The id.
    pub id: String,
    /// The id your page passed to the player for this viewer, as it was sent.
    pub viewer_ref: String,
    /// The seconds this viewer watched of the Live Stream the Video was recorded from. Each
    /// minute of the live they watched any part of counts as 60 seconds, once. 0 for a Video
    /// that was not recorded from a live. Do not add it to `on_demand_seconds_watched`: the
    /// same part can be in both.
    pub live_seconds_watched: i64,
    /// The seconds of the Video this viewer has played, in any session or on any device.
    /// A part played again counts once. Exact to one hundredth of the Video's duration.
    pub on_demand_seconds_watched: i64,
    /// When the nightly count last changed this row's viewing.
    pub changed_at: Option<String>,
}

impl FromWire for ViewerRow {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            viewer_ref: wire::req(a, "viewer_ref")?,
            live_seconds_watched: wire::req(a, "live_seconds_watched")?,
            on_demand_seconds_watched: wire::req(a, "on_demand_seconds_watched")?,
            changed_at: wire::opt(a, "changed_at")?,
        })
    }
}

/// Watch link.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WatchLink {
    /// The id.
    pub id: String,
    /// The Team this belongs to.
    pub team_id: String,
    /// Who made this: a `user` (a person in the dashboard) or an `api_key` (an API Token),
    /// with its ID. Null once that person or token has been deleted.
    pub created_by: Option<Maker>,
    /// The name you gave the Watch Link, to tell your links apart, or null if none was
    /// given.
    pub label: Option<String>,
    /// Text drawn over the player for everyone who watches through this link, so a leaked
    /// recording shows who the link was given to. Null when there is no watermark.
    pub viewer_watermark: Option<String>,
    /// True when anyone who has the link may also save the Video's source file. False when
    /// the link is for watching only. The choice stays true after the team moves to the Free
    /// plan, but the link gives no download there.
    pub allows_download: bool,
    /// `active` while the link opens, `expired` once `expires_at` has passed, and `revoked`
    /// once it has been revoked.
    pub status: WatchLinkStatus,
    /// When the link stops opening, or null if it never expires.
    pub expires_at: Option<String>,
    /// When someone last started playback through the link, or null if nobody has yet.
    pub last_accessed_at: Option<String>,
    /// When the link was created.
    pub created_at: String,
}

impl FromWire for WatchLink {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            team_id: wire::req(a, "team_id")?,
            created_by: wire::opt(a, "created_by")?,
            label: wire::opt(a, "label")?,
            viewer_watermark: wire::opt(a, "viewer_watermark")?,
            allows_download: wire::req(a, "allows_download")?,
            status: wire::req(a, "status")?,
            expires_at: wire::opt(a, "expires_at")?,
            last_accessed_at: wire::opt(a, "last_accessed_at")?,
            created_at: wire::req(a, "created_at")?,
        })
    }
}

/// Webhook dead letter.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WebhookDeadLetter {
    /// The id.
    pub id: String,
    /// The id of the event that could not be delivered. It matches `meta.event_id` in the
    /// payload, so you can tell whether you already handled the event another way.
    pub event_id: String,
    /// The event's name, such as `processing.completed`, or `unknown` if the payload has
    /// none.
    pub event_type: String,
    /// How many delivery attempts failed before Lakeview gave up and kept the event as a
    /// Dead Letter.
    pub attempt_count: i64,
    /// One entry per failed attempt, oldest first: the attempt number, the HTTP status your
    /// endpoint answered with (null if it never answered), the error, and when it happened.
    pub error_history: Vec<WebhookDeadLetterErrorHistory>,
    /// The event body Lakeview tried to send, exactly as it would have been delivered.
    pub payload: serde_json::Map<String, serde_json::Value>,
    /// When the event became a Dead Letter, after its last attempt failed.
    pub created_at: String,
}

impl FromWire for WebhookDeadLetter {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            event_id: wire::req(a, "event_id")?,
            event_type: wire::req(a, "event_type")?,
            attempt_count: wire::req(a, "attempt_count")?,
            error_history: wire::req(a, "error_history")?,
            payload: wire::req(a, "payload")?,
            created_at: wire::req(a, "created_at")?,
        })
    }
}

/// Webhook dead letter error history.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WebhookDeadLetterErrorHistory {
    /// Which delivery attempt this was for the event, starting at 1.
    pub attempt: i64,
    /// The HTTP status your endpoint answered with, or null if it never answered, for example because the connection timed out.
    pub status_code: Option<i64>,
    /// The error Lakeview got for the attempt, cut to 1000 characters, or null when there was none.
    pub error_message: Option<String>,
    /// When the attempt was made.
    pub occurred_at: Option<String>,
}

impl FromWire for WebhookDeadLetterErrorHistory {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let _ = doc;
        Ok(Self {
            attempt: wire::req(o, "attempt")?,
            status_code: wire::opt(o, "status_code")?,
            error_message: wire::opt(o, "error_message")?,
            occurred_at: wire::opt(o, "occurred_at")?,
        })
    }
}

/// Webhook delivery attempt.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WebhookDeliveryAttempt {
    /// The id.
    pub id: String,
    /// The id of the event this attempt delivered. Retries of one event share it.
    pub event_id: String,
    /// The name of the event this attempt delivered, as in the payload's `event`.
    pub event: String,
    /// Which try this was for the event, starting at 1.
    pub attempt_number: i64,
    /// The HTTP status your endpoint answered with, or null if it never answered, for
    /// example because the connection timed out.
    pub http_status_code: Option<i64>,
    /// How long the request took, in milliseconds, or null if it was not measured.
    pub response_time_ms: Option<i64>,
    /// The error Lakeview got for a failed attempt, cut to 1000 characters, or null when
    /// there was none.
    pub error_message: Option<String>,
    /// When the attempt was made.
    pub created_at: String,
}

impl FromWire for WebhookDeliveryAttempt {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            event_id: wire::req(a, "event_id")?,
            event: wire::req(a, "event")?,
            attempt_number: wire::req(a, "attempt_number")?,
            http_status_code: wire::opt(a, "http_status_code")?,
            response_time_ms: wire::opt(a, "response_time_ms")?,
            error_message: wire::opt(a, "error_message")?,
            created_at: wire::req(a, "created_at")?,
        })
    }
}

/// Webhook endpoint.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WebhookEndpoint {
    /// The id.
    pub id: String,
    /// The HTTPS address Lakeview sends events to.
    pub url: String,
    /// The events this endpoint receives: event names such as `processing.completed`, a
    /// family wildcard such as `livestream.*`, or `*` for every lifecycle event. `*`
    /// leaves out `operation.succeeded` and `operation.failed`: add `operation.*` or name
    /// the one you want.
    pub subscriptions: Vec<String>,
    /// `active` while events are sent here, `disabled` when they are not. Lakeview disables
    /// an endpoint itself after too many deliveries in a row fail every retry; set it back
    /// to `active` to resume.
    pub status: WebhookEndpointStatus,
    /// Whether this is your default endpoint. It is only a label: the default endpoint
    /// behaves like any other.
    pub is_default: bool,
    /// When the endpoint was created.
    pub created_at: String,
    /// When the endpoint was last changed.
    pub updated_at: String,
    /// The secret Lakeview signs each delivery with, so you can check a request really came
    /// from Lakeview. It is returned only when the endpoint is created and when its secret
    /// is rotated, so store it then.
    pub signing_secret: Option<crate::Secret>,
}

impl FromWire for WebhookEndpoint {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        let o = wire::object(v)?;
        let a = wire::attributes(o);
        let _ = doc;
        Ok(Self {
            id: wire::resource_id(o)?,
            url: wire::req(a, "url")?,
            subscriptions: wire::req(a, "subscriptions")?,
            status: wire::req(a, "status")?,
            is_default: wire::req(a, "is_default")?,
            created_at: wire::req(a, "created_at")?,
            updated_at: wire::req(a, "updated_at")?,
            signing_secret: wire::opt(a, "signing_secret")?,
        })
    }
}

/// A model's schema, the wire names it reads, and its decoder, which gives the model's `Debug` text.
#[cfg(test)]
pub(crate) type ModelRow = (&'static str, &'static [&'static str], fn(&Value) -> Result<String, WireError>);

/// Every model read from a component schema, with the wire names it reads.
#[cfg(test)]
pub(crate) const MODELS: &[ModelRow] = &[
    (
        "AddedLiveEventRegistrationResource",
        &[
            "id",
            "live_event_id",
            "first_name",
            "last_name",
            "email",
            "external_id",
            "registered_at",
            "attended",
            "first_joined_at",
            "minutes_watched",
            "join_url",
        ],
        |v| AddedLiveEventRegistration::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    ("ApiTokenResource", &["id", "name", "abilities", "last_used_at", "created_at"], |v| {
        ApiToken::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("AssetResource", &["id", "type", "language", "ordinal", "status", "origin"], |v| {
        Asset::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("AudioTrackResource", &["id", "key", "label", "language", "is_primary", "is_playable"], |v| {
        AudioTrack::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("CapabilityResource", &["id", "actions", "plan", "test_account"], |v| {
        Capability::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("CaptionTranslationResource", &["id", "language", "status", "detail"], |v| {
        CaptionTranslation::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("ChaptersResource", &["id", "chapters"], |v| {
        Chapters::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    (
        "CostEstimateResource",
        &["id", "meters", "would_incur_overage", "would_cross_budget", "verdict", "reason", "estimated_cost"],
        |v| CostEstimate::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "CreatedFolderShareLinkResource",
        &[
            "id",
            "team_id",
            "created_by",
            "label",
            "allows_download",
            "status",
            "expires_at",
            "last_accessed_at",
            "created_at",
            "url",
        ],
        |v| CreatedFolderShareLink::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "CreatedWatchLinkResource",
        &[
            "id",
            "team_id",
            "created_by",
            "label",
            "viewer_watermark",
            "allows_download",
            "status",
            "expires_at",
            "last_accessed_at",
            "created_at",
            "url",
        ],
        |v| CreatedWatchLink::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "DailyRowResource",
        &[
            "id",
            "video_id",
            "date",
            "plays",
            "loads",
            "viewers",
            "minutes_watched",
            "completion_rate",
            "average_percent_watched",
            "changed_at",
            "video_deleted",
            "custom_fields",
        ],
        |v| DailyRow::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    ("DuplicateContentResource", &["id", "duplicate", "video"], |v| {
        DuplicateContent::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    (
        "EventFileResource",
        &["id", "live_event_id", "name", "size_bytes", "guest_name", "is_shared", "shared_at", "opens_count"],
        |v| EventFile::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    ("ExportManifestResource", &["id", "export", "counts", "videos", "objects", "skipped"], |v| {
        ExportManifest::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    (
        "ExportOperationResource",
        &["id", "team_id", "created_by", "type", "status", "rollup", "error", "poll_after_seconds", "manifest"],
        |v| ExportOperation::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    ("FieldSchemaResource", &["id", "team_id", "name", "is_default", "fields"], |v| {
        FieldSchema::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    (
        "FolderResource",
        &[
            "id",
            "team_id",
            "created_by",
            "name",
            "parent_id",
            "created_at",
            "updated_at",
            "relationships.parent",
            "relationships.subfolders",
            "relationships.videos",
            "meta.videos_count",
            "meta.subfolders_count",
        ],
        |v| Folder::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "FolderShareLinkResource",
        &[
            "id",
            "team_id",
            "created_by",
            "label",
            "allows_download",
            "status",
            "expires_at",
            "last_accessed_at",
            "created_at",
        ],
        |v| FolderShareLink::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "HlsLinkResource",
        &[
            "id",
            "team_id",
            "created_by",
            "screening_id",
            "label",
            "url",
            "status",
            "expires_at",
            "last_accessed_at",
            "plays",
            "last_played_at",
            "created_at",
        ],
        |v| HlsLink::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "ImportOperationResource",
        &["id", "team_id", "created_by", "type", "status", "rollup", "video_ids", "failures", "poll_after_seconds"],
        |v| ImportOperation::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "LiveEventResource",
        &[
            "id",
            "title",
            "source",
            "state",
            "scheduled_start_at",
            "planned_minutes",
            "timezone",
            "went_live_at",
            "ended_at",
            "page_url",
            "embed_only",
            "registration_limit",
            "live_stream_id",
            "replay_video_id",
            "ingest",
        ],
        |v| LiveEvent::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "LiveEventRegistrationResource",
        &[
            "id",
            "live_event_id",
            "first_name",
            "last_name",
            "email",
            "external_id",
            "registered_at",
            "attended",
            "first_joined_at",
            "minutes_watched",
        ],
        |v| LiveEventRegistration::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    ("LiveHostPreviewGrantResource", &["id", "grant", "exp", "pass_url"], |v| {
        LiveHostPreviewGrant::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("LivePlaybackResource", &["id", "playable", "full", "overflow", "master_url", "whep_url", "transcript"], |v| {
        LivePlayback::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    (
        "LiveRowResource",
        &[
            "id",
            "live_stream_id",
            "recording_video_id",
            "date",
            "plays",
            "loads",
            "viewers",
            "minutes_watched",
            "completion_rate",
            "average_percent_watched",
            "changed_at",
        ],
        |v| LiveRow::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "LiveStreamResource",
        &[
            "id",
            "team_id",
            "created_by",
            "title",
            "custom_fields",
            "field_schema_id",
            "not_matching_fields",
            "status",
            "feeder_kind",
            "video_id",
            "watch_url",
            "video_url",
            "dvr_mode",
            "recording_pending",
            "latency_tier",
            "feed_connected",
            "viewers",
            "scheduled_start_at",
            "planned_minutes",
            "preparation",
            "ingest_server_url",
            "feed_last_seen_at",
            "reserved_at",
            "feed_connected_at",
            "went_live_at",
            "ended_at",
            "archived_at",
            "created_at",
            "updated_at",
            "bridge",
            "restream_destinations",
        ],
        |v| LiveStream::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "LiveStreamCredentialResource",
        &[
            "id",
            "team_id",
            "created_by",
            "title",
            "custom_fields",
            "field_schema_id",
            "not_matching_fields",
            "status",
            "feeder_kind",
            "video_id",
            "watch_url",
            "video_url",
            "dvr_mode",
            "recording_pending",
            "latency_tier",
            "feed_connected",
            "viewers",
            "scheduled_start_at",
            "planned_minutes",
            "preparation",
            "ingest_server_url",
            "feed_last_seen_at",
            "reserved_at",
            "feed_connected_at",
            "went_live_at",
            "ended_at",
            "archived_at",
            "created_at",
            "updated_at",
            "bridge",
            "restream_destinations",
            "ingest",
        ],
        |v| LiveStreamCredential::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    ("Maker", &["type", "id"], |v| Maker::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))),
    (
        "OperationResource",
        &[
            "id",
            "type",
            "status",
            "status_reason",
            "progress",
            "result",
            "error",
            "poll_after_seconds",
            "partial",
            "cost",
            "preserved_caption_count",
            "relationships.subject",
        ],
        |v| Operation::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "OperationCost",
        &["meters", "would_incur_overage", "would_cross_budget", "verdict", "reason", "estimated_cost"],
        |v| OperationCost::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "PlaybackResource",
        &[
            "id",
            "playable",
            "playlist_url",
            "storyboard_url",
            "chapters_url",
            "chapters_json_url",
            "captions",
            "audio_tracks",
            "token",
        ],
        |v| Playback::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    ("ProcessingJobResource", &["id", "kind", "status", "stages"], |v| {
        ProcessingJob::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("PublicLinkResource", &["id", "team_id", "created_by", "url", "last_accessed_at", "created_at"], |v| {
        PublicLink::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("RenditionResource", &["id", "kind", "resolution_label", "bitrate", "status"], |v| {
        Rendition::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    (
        "RestreamDestinationResource",
        &[
            "id",
            "label",
            "platform",
            "url",
            "state",
            "delivery",
            "delivery_refusal",
            "failure_reason",
            "state_changed_at",
        ],
        |v| RestreamDestination::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "ScreeningResource",
        &["id", "title", "label", "status", "starts_at", "ended_at", "loops", "items", "clock"],
        |v| Screening::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    ("ScreeningPlaybackResource", &["id", "screening_id", "pass_url"], |v| {
        ScreeningPlayback::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("SearchResource", &["id", "index_status", "overage", "moments"], |v| {
        Search::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("StorageSyncStatusResource", &["id", "level_bytes", "ledger_bytes", "drift_bytes", "in_sync", "synced_at"], |v| {
        StorageSyncStatus::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("StudioGuestLinkResource", &["id", "url", "expires_at"], |v| {
        StudioGuestLink::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("TagResource", &["id", "team_id", "created_by", "name"], |v| {
        Tag::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("TeamEmbedOriginsResource", &["id", "origins"], |v| {
        TeamEmbedOrigins::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("TeamOverageBudgetResource", &["id", "budget_cents", "projected_overage_cents", "headroom_cents", "state"], |v| {
        TeamOverageBudget::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("TeamUsageResource", &["id", "meters", "entitlements", "budget", "live"], |v| {
        TeamUsage::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("TestAccountResource", &["id", "token", "expires_at", "claim_url", "mcp_url", "claude_mcp_add"], |v| {
        TestAccount::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("TranscriptResource", &["id", "language", "version", "rebuilds_captions", "segments"], |v| {
        Transcript::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    ("TranscriptExportResource", &["id", "format", "filename", "content"], |v| {
        TranscriptExport::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    (
        "UploadSessionResource",
        &[
            "id",
            "team_id",
            "created_by",
            "file_name",
            "content_type",
            "file_size",
            "part_size",
            "total_parts",
            "status",
            "video_id",
            "purpose",
            "target_video_id",
            "presigned_urls",
            "completed_parts",
            "created_at",
            "updated_at",
        ],
        |v| UploadSession::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "VideoResource",
        &[
            "id",
            "team_id",
            "created_by",
            "title",
            "description",
            "tags",
            "custom_fields",
            "field_schema_id",
            "not_matching_fields",
            "status",
            "origin",
            "live_stream_id",
            "archived_at",
            "archived_reason",
            "replaced_at",
            "orientation",
            "duration",
            "thumbnail_url",
            "resolution_width",
            "resolution_height",
            "file_size",
            "mime_type",
            "folder_id",
            "processing_status",
            "processing_stages",
            "search_listing",
            "search_markup",
            "created_at",
            "updated_at",
            "relationships.renditions",
            "relationships.assets",
            "relationships.audio_tracks",
            "relationships.latest_processing_job",
            "relationships.folder",
            "meta.available_actions",
        ],
        |v| Video::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    ("VideoTotalsResource", &["id", "whole", "live", "on_demand"], |v| {
        VideoTotals::from_wire(v, &Doc::none()).map(|model| format!("{model:?}"))
    }),
    (
        "ViewerRowResource",
        &["id", "viewer_ref", "live_seconds_watched", "on_demand_seconds_watched", "changed_at"],
        |v| ViewerRow::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "WatchLinkResource",
        &[
            "id",
            "team_id",
            "created_by",
            "label",
            "viewer_watermark",
            "allows_download",
            "status",
            "expires_at",
            "last_accessed_at",
            "created_at",
        ],
        |v| WatchLink::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "WebhookDeadLetterResource",
        &["id", "event_id", "event_type", "attempt_count", "error_history", "payload", "created_at"],
        |v| WebhookDeadLetter::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "WebhookDeliveryAttemptResource",
        &[
            "id",
            "event_id",
            "event",
            "attempt_number",
            "http_status_code",
            "response_time_ms",
            "error_message",
            "created_at",
        ],
        |v| WebhookDeliveryAttempt::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
    (
        "WebhookEndpointResource",
        &["id", "url", "subscriptions", "status", "is_default", "created_at", "updated_at", "signing_secret"],
        |v| WebhookEndpoint::from_wire(v, &Doc::none()).map(|model| format!("{model:?}")),
    ),
];

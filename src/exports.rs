//! Downloading an export: every file of one Video, or of the whole library.

use crate::generated::models::{ExportManifest, ExportOperation};
use crate::generated::resources::Exports;
use crate::http::{ApiRequest, BoxFuture, StorageJob};
use crate::operations::{at_least_one_poll, poll, DEFAULT_MAX_POLLS};
use crate::wire::{enc, object, opt, req, Doc, FromWire, WireError};
use crate::{Client, Error, Flow, PresignedUrl};
use serde_json::{json, Value};
use std::future::IntoFuture;
use std::path::{Path, PathBuf};

/// One file of an export: where it goes and where to fetch it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportObject {
    /// The Video the file belongs to.
    pub video_id: String,
    /// What the file is: `source`, `rendition`, `asset`.
    pub kind: String,
    /// The kind's own type, such as a caption's, when it has one.
    pub r#type: Option<String>,
    /// The file's language, when it has one.
    pub language: Option<String>,
    /// The path of the file inside the export.
    pub key: String,
    /// Where to download it. The link expires.
    pub url: PresignedUrl,
}

impl FromWire for ExportObject {
    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        let o = object(v)?;
        Ok(Self {
            video_id: req(o, "video_id")?,
            kind: req(o, "kind")?,
            r#type: opt(o, "type")?,
            language: opt(o, "language")?,
            key: req(o, "key")?,
            url: req(o, "url")?,
        })
    }
}

/// How far a download has come, given to the progress callback after each file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExportProgress {
    /// Files written so far.
    pub objects_completed: u64,
    /// Files the export has.
    pub total_objects: u64,
    /// Bytes written so far.
    pub bytes_downloaded: u64,
}

/// What a download ended with.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExportOutcome {
    /// The keys of the files written, in order.
    pub downloaded_keys: Vec<String>,
    /// True when the progress callback stopped the download early.
    pub paused: bool,
}

/// An export download about to start; made by [`Exports::video`] and
/// [`Exports::library`]. Set what you need, then `.await` it.
///
/// Each file is written beside its final place and moved there when complete, so a
/// download that fails or is dropped half way leaves no partial file.
#[must_use = "a download does nothing until it is awaited"]
pub struct ExportDownload<'a> {
    client: &'a Client,
    video_id: Option<String>,
    destination: PathBuf,
    tiers: Vec<String>,
    max_polls: u32,
    on_progress: Option<Box<dyn FnMut(ExportProgress) -> Flow + Send + 'a>>,
}

impl std::fmt::Debug for ExportDownload<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExportDownload").field("destination", &self.destination).finish_non_exhaustive()
    }
}

impl<'a> ExportDownload<'a> {
    /// Which files to add to the Sources: `renditions`, `assets`.
    pub fn tiers<T: Into<String>>(mut self, tiers: impl IntoIterator<Item = T>) -> Self {
        self.tiers = tiers.into_iter().map(Into::into).collect();
        self
    }

    /// How many times a library export is polled before giving up. With 0, the
    /// download fails with [`Error::InvalidArgument`] and asks the API nothing.
    pub fn max_polls(mut self, max_polls: u32) -> Self {
        self.max_polls = max_polls;
        self
    }

    /// Called after each file. Return [`Flow::Pause`] to stop after this file.
    pub fn on_progress(mut self, on_progress: impl FnMut(ExportProgress) -> Flow + Send + 'a) -> Self {
        self.on_progress = Some(Box::new(on_progress));
        self
    }

    async fn run(mut self) -> Result<ExportOutcome, Error> {
        // Checked before the Export is started, which would otherwise run with nobody waiting for it.
        at_least_one_poll(self.max_polls)?;
        let client = &self.client.traced();
        let export_id = match &self.video_id {
            Some(_) => None,
            None => {
                let mut request = ApiRequest::new("POST", "/exports".to_owned());
                if !self.tiers.is_empty() {
                    request = request.json(json!({ "tiers": self.tiers }));
                }
                Some(client.send(request).await?.one::<ExportOperation>()?.id)
            }
        };
        let mut manifest =
            read_manifest(client, self.video_id.as_deref(), &self.tiers, self.max_polls, export_id.as_deref()).await?;
        let keys: Vec<String> = manifest.objects.iter().map(|object| object.key.clone()).collect();
        let mut outcome = ExportOutcome { downloaded_keys: Vec::new(), paused: false };
        let mut bytes_downloaded = 0;
        for key in &keys {
            let mut refetched = 0;
            let bytes = loop {
                let object = manifest.objects.iter().find(|object| &object.key == key);
                let url = object.ok_or_else(|| Error::ExportKeyDropped { key: key.clone() })?.url.clone();
                match download(client, &url, &self.destination, key).await {
                    Ok(bytes) => break bytes,
                    // The links of a manifest expire together; a fresh manifest has fresh ones.
                    Err(Error::Storage { status: Some(403), .. }) if refetched < MAX_REFETCHES => {
                        refetched += 1;
                        manifest = read_manifest(
                            client,
                            self.video_id.as_deref(),
                            &self.tiers,
                            self.max_polls,
                            export_id.as_deref(),
                        )
                        .await?;
                    }
                    Err(error) => return Err(error),
                }
            };
            bytes_downloaded += bytes;
            outcome.downloaded_keys.push(key.clone());
            let progress = ExportProgress {
                objects_completed: outcome.downloaded_keys.len() as u64,
                total_objects: keys.len() as u64,
                bytes_downloaded,
            };
            if let Some(callback) = self.on_progress.as_mut() {
                if callback(progress) == Flow::Pause {
                    outcome.paused = true;
                    break;
                }
            }
        }
        Ok(outcome)
    }
}

impl<'a> IntoFuture for ExportDownload<'a> {
    type Output = Result<ExportOutcome, Error>;
    type IntoFuture = BoxFuture<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.run())
    }
}

/// Reads the manifest: asks for a Video's, polls a library export's.
async fn read_manifest(
    client: &Client,
    video_id: Option<&str>,
    tiers: &[String],
    max_polls: u32,
    export_id: Option<&str>,
) -> Result<ExportManifest, Error> {
    let manifest = match (video_id, export_id) {
        (Some(video_id), _) => {
            let mut request = ApiRequest::new("GET", format!("/videos/{}/export", enc(video_id)));
            if !tiers.is_empty() {
                request = request.query(vec![("tiers".to_owned(), tiers.join(","))]);
            }
            client.send(request).await?.whole::<ExportManifest>()?
        }
        (None, Some(id)) => {
            let export: ExportOperation = poll(client, format!("/exports/{}", enc(id)), id, max_polls).await?.one()?;
            export.manifest.ok_or(Error::ExportManifestMissing)?
        }
        (None, None) => return Err(Error::ExportManifestMissing),
    };
    // Checked before anything is fetched, so an unsafe manifest writes nothing at all.
    match manifest.objects.iter().find(|object| !is_safe_key(&object.key)) {
        Some(unsafe_object) => Err(Error::UnsafeExportKey { key: unsafe_object.key.clone() }),
        None => Ok(manifest),
    }
}

/// How many times the manifest is read again for one file whose link has expired.
const MAX_REFETCHES: u32 = 2;

impl<'a> Exports<'a> {
    /// Downloads every file of a Video into `destination`, each at its `key`.
    ///
    /// ```no_run
    /// # async fn run(lakeview: lakeview::Client) -> Result<(), lakeview::Error> {
    /// let outcome = lakeview.exports().video("vid-1", "backup").tiers(["renditions"]).await?;
    /// println!("{} files", outcome.downloaded_keys.len());
    /// # Ok(())
    /// # }
    /// ```
    pub fn video(&self, video_id: impl Into<String>, destination: impl AsRef<Path>) -> ExportDownload<'a> {
        ExportDownload { video_id: Some(video_id.into()), ..self.library(destination) }
    }

    /// Exports the whole library: starts the Export, waits for it, and downloads
    /// every file into `destination`.
    pub fn library(&self, destination: impl AsRef<Path>) -> ExportDownload<'a> {
        ExportDownload {
            client: self.client,
            video_id: None,
            destination: destination.as_ref().to_owned(),
            tiers: Vec::new(),
            max_polls: DEFAULT_MAX_POLLS,
            on_progress: None,
        }
    }
}

/// Whether a manifest key stays inside the destination folder when joined to it.
fn is_safe_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    let drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    // On Windows a later segment such as `C:x` would replace the whole path when joined.
    let colon = cfg!(windows) && key.contains(':');
    !key.is_empty()
        && !key.starts_with(['/', '\\'])
        && !drive
        && !colon
        && !key.split(['/', '\\']).any(|segment| segment == "..")
}

/// A file being downloaded, under its temporary name. Dropping it deletes the file,
/// which does nothing once the file has been moved to its final place. A download can
/// stop without returning, when its future is dropped by a timeout or a shutdown, and
/// only a `Drop` runs then.
struct Partial(PathBuf);

impl Drop for Partial {
    fn drop(&mut self) {
        // Best effort: the download's own error is the one to report.
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Downloads one file to `destination/key`. It is written beside its final place
/// and moved there when complete, so a download that fails or is dropped half way
/// leaves no partial file.
async fn download(client: &Client, url: &PresignedUrl, destination: &Path, key: &str) -> Result<u64, Error> {
    tokio::fs::create_dir_all(destination).await?;
    let root = tokio::fs::canonicalize(destination).await?;
    let key_path = Path::new(key);
    // A symbolic link inside the destination could still lead out of it, so each folder
    // of the key is made only below one that is known to be inside.
    let mut folder = root.clone();
    for segment in key_path.parent().into_iter().flat_map(Path::iter) {
        let next = folder.join(segment);
        match tokio::fs::create_dir(&next).await {
            Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => return Err(error.into()),
            _ => {}
        }
        folder = tokio::fs::canonicalize(&next).await?;
        if !folder.starts_with(&root) {
            return Err(Error::UnsafeExportKey { key: key.to_owned() });
        }
    }
    let name = key_path.file_name().unwrap_or_default();
    let mut partial_name = name.to_owned();
    partial_name.push(format!(".{}.part", crate::trace::ulid()));
    let partial = Partial(folder.join(partial_name));
    let done = client.connection.storage(url.expose(), StorageJob::Download(&partial.0)).await?;
    tokio::fs::rename(&partial.0, folder.join(name)).await?;
    Ok(done.bytes)
}

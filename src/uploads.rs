//! Uploading a file in parts: a Video or an audio track.

use crate::generated::models::{AudioTrack, UploadSession, Video};
use crate::generated::resources::{AudioTracks, Uploads};
use crate::http::{ApiRequest, BoxFuture};
use crate::wire::enc;
use crate::{Client, Error, Flow};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::future::IntoFuture;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

/// How far an upload has come, given to the progress callback after each part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct UploadProgress {
    /// Bytes that are in storage, parts from an earlier run included.
    pub bytes_uploaded: u64,
    /// The file's size.
    pub total_bytes: u64,
    /// Parts that are in storage.
    pub parts_completed: u64,
    /// Parts the file has.
    pub total_parts: u64,
}

/// What an upload ended with.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UploadResult {
    /// False when the progress callback paused the upload; resume it with
    /// [`Uploads::resume`] and [`session_id`](Self::session_id).
    pub complete: bool,
    /// The Upload Session's id.
    pub session_id: String,
    /// The Video, once the upload is complete.
    pub video: Option<Video>,
}

impl UploadResult {
    /// The Video's id, once the upload is complete.
    pub fn video_id(&self) -> Option<&str> {
        self.video.as_ref().map(|video| video.id.as_str())
    }
}

type OnSession<'a> = Box<dyn FnOnce(&str) + Send + 'a>;
type OnProgress<'a> = Box<dyn FnMut(UploadProgress) -> Flow + Send + 'a>;

/// An upload about to start; made by [`Uploads::start`] and [`Uploads::resume`].
/// Set what you need, then `.await` it.
#[must_use = "an upload does nothing until it is awaited"]
pub struct Upload<'a> {
    client: &'a Client,
    file: PathBuf,
    resume: Option<String>,
    content_type: Option<String>,
    source_metadata: Map<String, Value>,
    folder_id: Option<String>,
    on_progress: Option<OnProgress<'a>>,
    on_session: Option<OnSession<'a>>,
}

impl std::fmt::Debug for Upload<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Upload").field("file", &self.file).field("resume", &self.resume).finish_non_exhaustive()
    }
}

impl<'a> Upload<'a> {
    /// The file's content type, for a file whose ending does not say it. Ignored
    /// when resuming: the Upload Session already has one.
    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }

    /// What you know about the file, sent when the upload is finalized:
    /// `duration_seconds`, `resolution_width`, `resolution_height` and any other key.
    pub fn source_metadata(mut self, source_metadata: Map<String, Value>) -> Self {
        self.source_metadata = source_metadata;
        self
    }

    /// The Folder to file the new Video in.
    pub fn folder_id(mut self, folder_id: impl Into<String>) -> Self {
        self.folder_id = Some(folder_id.into());
        self
    }

    /// Called after each part. Return [`Flow::Pause`] to stop after this part; the
    /// result then has `complete: false`.
    pub fn on_progress(mut self, on_progress: impl FnMut(UploadProgress) -> Flow + Send + 'a) -> Self {
        self.on_progress = Some(Box::new(on_progress));
        self
    }

    /// Called once with the Upload Session's id, before the first part is sent. Keep
    /// the id: when the upload then fails part-way, it is what [`Uploads::resume`] and
    /// `uploads().cancel` take.
    pub fn on_session(mut self, on_session: impl FnOnce(&str) + Send + 'a) -> Self {
        self.on_session = Some(Box::new(on_session));
        self
    }

    async fn run(mut self) -> Result<UploadResult, Error> {
        let client = self.client;
        refuse_own_key(client)?;
        let size = file_size(&self.file).await?;
        let session: UploadSession = match &self.resume {
            Some(id) => client.send(ApiRequest::new("POST", format!("/uploads/{}/resume", enc(id)))).await?.one()?,
            None => {
                let name = file_name(&self.file);
                let content_type = self.content_type.take().or_else(|| known_type(&self.file, VIDEO_TYPES));
                let content_type = content_type
                    .ok_or_else(|| invalid(format!("no content type is known for the ending of {name}; pass one")))?;
                let body = json!({ "file_name": name, "file_size": size, "content_type": content_type });
                client.send(ApiRequest::new("POST", "/uploads".to_owned()).json(body)).await?.one()?
            }
        };
        if let Some(on_session) = self.on_session.take() {
            on_session(&session.id);
        }
        let Some(parts) = send_parts(client, &self.file, size, &session, self.on_progress.as_mut()).await? else {
            return Ok(UploadResult { complete: false, session_id: session.id, video: None });
        };
        // The three keys the API reads are always sent, so "not known" is a clear null.
        let mut source_metadata = Map::new();
        for key in ["duration_seconds", "resolution_width", "resolution_height"] {
            source_metadata.insert(key.to_owned(), Value::Null);
        }
        source_metadata.extend(self.source_metadata);
        let mut body = json!({ "parts": parts, "source_metadata": source_metadata });
        if let Some(folder_id) = &self.folder_id {
            body["folder_id"] = Value::String(folder_id.clone());
        }
        let path = format!("/uploads/{}/finalize", enc(&session.id));
        let video = client.send(ApiRequest::new("POST", path).json(body)).await?.one()?;
        Ok(UploadResult { complete: true, session_id: session.id, video: Some(video) })
    }
}

impl<'a> IntoFuture for Upload<'a> {
    type Output = Result<UploadResult, Error>;
    type IntoFuture = BoxFuture<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.run())
    }
}

impl<'a> Uploads<'a> {
    /// Uploads a file as a new Video: creates the Upload Session, sends the parts one
    /// at a time and finalizes it.
    ///
    /// ```no_run
    /// # async fn run(lakeview: lakeview::Client) -> Result<(), lakeview::Error> {
    /// let upload = lakeview.uploads().start("talk.mp4").await?;
    /// println!("{:?}", upload.video_id());
    /// # Ok(())
    /// # }
    /// ```
    pub fn start(&self, file: impl AsRef<Path>) -> Upload<'a> {
        Upload {
            client: self.client,
            file: file.as_ref().to_owned(),
            resume: None,
            content_type: None,
            source_metadata: Map::new(),
            folder_id: None,
            on_progress: None,
            on_session: None,
        }
    }

    /// Goes on with a paused or interrupted upload of the same file: only the parts
    /// the API does not have yet are sent.
    pub fn resume(&self, upload_session_id: impl Into<String>, file: impl AsRef<Path>) -> Upload<'a> {
        Upload { resume: Some(upload_session_id.into()), ..self.start(file) }
    }
}

impl AudioTracks<'_> {
    /// Uploads an aac, mp3 or wav file in parts as another audio track of the Video.
    /// `duration_seconds` is the file's length: Lakeview refuses the upload when it is too
    /// far from the Video's own.
    ///
    /// ```no_run
    /// # async fn run(lakeview: lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
    /// let track = lakeview.audio_tracks().upload(video_id, "spanish.mp3", 142).await?;
    /// println!("{}", track.id);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn upload(
        &self,
        video_id: &str,
        file: impl AsRef<Path>,
        duration_seconds: i64,
    ) -> Result<AudioTrack, Error> {
        let client = self.client;
        let file = file.as_ref();
        refuse_own_key(client)?;
        let size = file_size(file).await?;
        let name = file_name(file);
        let content_type = known_type(file, AUDIO_TYPES)
            .ok_or_else(|| invalid(format!("{name} cannot be an audio track: Lakeview accepts aac, mp3 and wav")))?;
        let body = json!({ "file_name": name, "file_size": size, "content_type": content_type });
        let path = format!("/videos/{}/audio-track-uploads", enc(video_id));
        let session: UploadSession = client.send(ApiRequest::new("POST", path.clone()).json(body)).await?.one()?;
        // Only a callback pauses an upload, and there is none.
        let parts = send_parts(client, file, size, &session, None).await?;
        let parts = parts.ok_or_else(|| invalid("the upload was paused".to_owned()))?;
        let body = json!({ "declared_duration_seconds": duration_seconds, "parts": parts });
        let path = format!("{path}/{}/finalize", enc(&session.id));
        client.send(ApiRequest::new("POST", path).json(body)).await?.one()
    }
}

/// An upload is more than one write, and the API refuses one key for two different ones.
fn refuse_own_key(client: &Client) -> Result<(), Error> {
    match client.idempotency_key {
        None => Ok(()),
        Some(_) => Err(invalid(
            "an upload is more than one write, and one key cannot stand for them all; use the client without a key"
                .to_owned(),
        )),
    }
}

const AUDIO_TYPES: &[(&str, &str)] = &[("aac", "audio/aac"), ("mp3", "audio/mpeg"), ("wav", "audio/wav")];

const VIDEO_TYPES: &[(&str, &str)] = &[
    ("mp4", "video/mp4"),
    ("webm", "video/webm"),
    ("mov", "video/quicktime"),
    ("qt", "video/quicktime"),
    ("mkv", "video/x-matroska"),
    ("ts", "video/mp2t"),
];

fn invalid(message: String) -> Error {
    Error::InvalidArgument(message)
}

/// The file's size. A missing or empty file is the caller's mistake, found before
/// anything is sent.
async fn file_size(file: &Path) -> Result<u64, Error> {
    match tokio::fs::metadata(file).await {
        Ok(found) if found.is_file() && found.len() > 0 => Ok(found.len()),
        Ok(found) if found.is_file() => Err(invalid(format!("{} is empty", file.display()))),
        _ => Err(invalid(format!("{} is not a file that can be read", file.display()))),
    }
}

/// The content type that goes with the file's ending.
fn known_type(file: &Path, types: &[(&str, &str)]) -> Option<String> {
    let ending = file.extension()?.to_string_lossy().to_ascii_lowercase();
    types.iter().find(|(known, _)| *known == ending).map(|(_, kind)| (*kind).to_owned())
}

fn file_name(file: &Path) -> String {
    file.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Sends the parts the session still misses, in the order the API lists them, and
/// returns every part for the finalize call. `None` when the callback paused.
async fn send_parts(
    client: &Client,
    file: &Path,
    size: u64,
    session: &UploadSession,
    mut on_progress: Option<&mut OnProgress<'_>>,
) -> Result<Option<Vec<Value>>, Error> {
    if u64::try_from(session.file_size).ok() != Some(size) {
        return Err(invalid(format!(
            "{} has {size} bytes, but the Upload Session is for a file of {}",
            file.display(),
            session.file_size
        )));
    }
    let part_size = u64::try_from(session.part_size).ok().filter(|size| *size > 0);
    let part_size = part_size.ok_or(Error::InvalidField { field: "part_size".to_owned(), status: 200 })?;
    let length_of =
        |number: u64| part_size.min(size.saturating_sub((number.saturating_sub(1)).saturating_mul(part_size)));
    let mut etags: BTreeMap<u64, String> = BTreeMap::new();
    for done in session.completed_parts.iter().flatten() {
        etags.insert(u64::try_from(done.part_number).unwrap_or_default(), done.etag.clone());
    }
    let mut uploaded: u64 = etags.keys().map(|number| length_of(*number)).sum();
    let total_parts = u64::try_from(session.total_parts).unwrap_or_default();
    let mut source = tokio::fs::File::open(file).await?;
    for part in session.presigned_urls.iter().flatten() {
        let number = u64::try_from(part.part_number).unwrap_or_default();
        let mut bytes = vec![0u8; length_of(number) as usize];
        source.seek(std::io::SeekFrom::Start((number.saturating_sub(1)) * part_size)).await?;
        source.read_exact(&mut bytes).await?;
        // Kept exactly as storage sent it, quotes included: the API compares it as is.
        etags.insert(number, client.connection.put_part(part.url.expose(), &bytes).await?);
        uploaded += bytes.len() as u64;
        let progress = UploadProgress {
            bytes_uploaded: uploaded,
            total_bytes: size,
            parts_completed: etags.len() as u64,
            total_parts,
        };
        if let Some(callback) = on_progress.as_mut() {
            if callback(progress) == Flow::Pause {
                return Ok(None);
            }
        }
    }
    Ok(Some(etags.into_iter().map(|(number, etag)| json!({ "part_number": number, "etag": etag })).collect()))
}

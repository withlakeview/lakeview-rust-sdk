//! Uploading a file in parts: a Video or an audio track.

use crate::generated::models::{AudioTrack, UploadSession, Video};
use crate::generated::resources::{AudioTracks, Uploads};
use crate::http::{ApiRequest, BoxFuture};
use crate::wire::enc;
use crate::{Client, Error};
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

/// What a finished upload made.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UploadResult {
    /// The Upload Session's id.
    pub session_id: String,
    /// The Video the file became.
    pub video: Video,
}

type OnProgress<'a> = Box<dyn FnMut(UploadProgress) + Send + 'a>;

/// Where an upload gets its Upload Session from.
enum Session {
    /// A new one, for a file of this content type.
    New { content_type: String },
    /// The one with this id, made earlier.
    Existing { id: String },
}

/// An upload about to start; made by [`Uploads::start`] and [`Uploads::resume`].
/// Set what you need, then `.await` it.
#[must_use = "an upload does nothing until it is awaited"]
pub struct Upload<'a> {
    client: &'a Client,
    file: PathBuf,
    session: Session,
    source_metadata: Map<String, Value>,
    folder_id: Option<String>,
    on_progress: Option<OnProgress<'a>>,
}

impl std::fmt::Debug for Upload<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let resumes = match &self.session {
            Session::New { .. } => None,
            Session::Existing { id } => Some(id),
        };
        f.debug_struct("Upload").field("file", &self.file).field("resume", &resumes).finish_non_exhaustive()
    }
}

impl<'a> Upload<'a> {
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

    /// Called after each part.
    pub fn on_progress(mut self, on_progress: impl FnMut(UploadProgress) + Send + 'a) -> Self {
        self.on_progress = Some(Box::new(on_progress));
        self
    }

    /// Sends the file. Errors carry `None` until the SDK reads the Upload Session.
    /// Every later error carries `Some(id)`, even if Lakeview finalized the upload
    /// and the SDK could not read the response.
    ///
    /// Check [`Uploads::get`] first. For `completed`, read the session's `video_id`.
    /// For `uploading`, call [`Uploads::resume`] with the same file. It requests
    /// finalization even when there are no missing parts.
    pub async fn send_with_session_id(self) -> Result<UploadResult, (Error, Option<String>)> {
        let mut session_id = None;
        self.run(&mut session_id).await.map_err(|error| (error, session_id))
    }

    async fn run(mut self, session_id: &mut Option<String>) -> Result<UploadResult, Error> {
        let client = self.client;
        refuse_own_key(client)?;
        let size = file_size(&self.file).await?;
        let session: UploadSession = match &self.session {
            Session::Existing { id } => {
                client.send(ApiRequest::new("POST", format!("/uploads/{}/resume", enc(id)))).await?.one()?
            }
            Session::New { content_type } => {
                let body =
                    json!({ "file_name": file_name(&self.file), "file_size": size, "content_type": content_type });
                client.send(ApiRequest::new("POST", "/uploads".to_owned()).json(body)).await?.one()?
            }
        };
        *session_id = Some(session.id.clone());
        let parts = send_parts(client, &self.file, size, &session, self.on_progress.as_mut()).await?;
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
        Ok(UploadResult { session_id: session.id, video })
    }
}

impl<'a> IntoFuture for Upload<'a> {
    type Output = Result<UploadResult, Error>;
    type IntoFuture = BoxFuture<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move { self.send_with_session_id().await.map_err(|(error, _)| error) })
    }
}

impl<'a> Uploads<'a> {
    /// Uploads a file as a new Video: creates the Upload Session, sends the parts one
    /// at a time and finalizes it. `content_type` is the file's own, such as `video/mp4`,
    /// sent as it is: Lakeview says which types it takes.
    ///
    /// ```no_run
    /// # async fn run(lakeview: lakeview::Client) -> Result<(), lakeview::Error> {
    /// let upload = lakeview.uploads().start("talk.mp4", "video/mp4").await?;
    /// println!("{}", upload.video.id);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// The upload runs to its end or fails.
    /// To keep the session id on errors after the SDK reads the session, call
    /// [`Upload::send_with_session_id`] before awaiting the upload.
    /// You can also create the Upload Session with [`create_session`](Self::create_session),
    /// keep its id, and send the file with [`resume`](Self::resume).
    pub fn start(&self, file: impl AsRef<Path>, content_type: impl Into<String>) -> Upload<'a> {
        self.upload(file, Session::New { content_type: content_type.into() })
    }

    /// Sends the missing parts of the same file to an Upload Session in `uploading`
    /// status. Check [`Uploads::get`] first if finalization may have succeeded.
    pub fn resume(&self, upload_session_id: impl Into<String>, file: impl AsRef<Path>) -> Upload<'a> {
        self.upload(file, Session::Existing { id: upload_session_id.into() })
    }

    fn upload(&self, file: impl AsRef<Path>, session: Session) -> Upload<'a> {
        Upload {
            client: self.client,
            file: file.as_ref().to_owned(),
            session,
            source_metadata: Map::new(),
            folder_id: None,
            on_progress: None,
        }
    }
}

impl AudioTracks<'_> {
    /// Uploads an audio file in parts as another audio track of the Video.
    /// `content_type` is the file's own, such as `audio/mpeg`, sent as it is: Lakeview
    /// says which types it takes. `duration_seconds` is the file's length: Lakeview
    /// refuses the upload when it is too far from the Video's own.
    ///
    /// ```no_run
    /// # async fn run(lakeview: lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
    /// let track = lakeview.audio_tracks().upload(video_id, "spanish.mp3", "audio/mpeg", 142).await?;
    /// println!("{}", track.id);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn upload(
        &self,
        video_id: &str,
        file: impl AsRef<Path>,
        content_type: &str,
        duration_seconds: i64,
    ) -> Result<AudioTrack, Error> {
        let client = self.client;
        let file = file.as_ref();
        refuse_own_key(client)?;
        let size = file_size(file).await?;
        let body = json!({ "file_name": file_name(file), "file_size": size, "content_type": content_type });
        let path = format!("/videos/{}/audio-track-uploads", enc(video_id));
        let session: UploadSession = client.send(ApiRequest::new("POST", path.clone()).json(body)).await?.one()?;
        let parts = send_parts(client, file, size, &session, None).await?;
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

fn file_name(file: &Path) -> String {
    file.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Sends the parts the session still misses, in the order the API lists them, and
/// returns every part for the finalize call.
async fn send_parts(
    client: &Client,
    file: &Path,
    size: u64,
    session: &UploadSession,
    mut on_progress: Option<&mut OnProgress<'_>>,
) -> Result<Vec<Value>, Error> {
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
            callback(progress);
        }
    }
    Ok(etags.into_iter().map(|(number, etag)| json!({ "part_number": number, "etag": etag })).collect())
}

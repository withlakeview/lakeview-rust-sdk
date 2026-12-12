//! Sending requests: the transport, the API's retry rules and storage's own.

use crate::error::ApiError;
use crate::generated::models::OperationCost;
use crate::secret::without_query;
use crate::wire::{Doc, FromWire, WireError};
use crate::Error;
use serde_json::Value;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

pub(crate) type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// No answer arrived. The message never holds the request's URL or headers.
#[derive(Debug)]
pub(crate) struct NoAnswer(pub String);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Target {
    Api,
    /// A part upload to a presigned URL.
    Storage,
    /// A download from a presigned URL.
    Download,
}

pub(crate) struct HttpRequest {
    pub target: Target,
    pub method: &'static str,
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<Vec<u8>>,
}

pub(crate) struct HttpResponse {
    pub status: u16,
    /// Names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: Box<dyn Body>,
}

impl HttpResponse {
    pub(crate) fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }
}

/// An answer's body, read a piece at a time so a download never sits in memory whole.
pub(crate) trait Body: Send {
    fn chunk(&mut self) -> BoxFuture<'_, Result<Option<Vec<u8>>, NoAnswer>>;
}

/// The seam the tests replace: everything the SDK sends goes through here.
pub(crate) trait Transport: Send + Sync {
    fn send(&self, request: HttpRequest) -> BoxFuture<'_, Result<HttpResponse, NoAnswer>>;
}

/// The other seam: every wait of the SDK.
pub(crate) trait Sleeper: Send + Sync {
    fn sleep(&self, time: Duration) -> BoxFuture<'_, ()>;
}

pub(crate) struct TokioSleeper;

impl Sleeper for TokioSleeper {
    fn sleep(&self, time: Duration) -> BoxFuture<'_, ()> {
        Box::pin(tokio::time::sleep(time))
    }
}

/// Seconds to connect to the API, and for its whole answer.
pub(crate) const API_TIME_LIMITS: (u64, u64) = (3, 8);
/// The same for a part upload to storage.
pub(crate) const STORAGE_TIME_LIMITS: (u64, u64) = (10, 300);
/// Seconds to connect for a download, and how long it may go without a byte arriving.
/// The whole transfer has no limit: an export file can be of any size.
pub(crate) const DOWNLOAD_TIME_LIMITS: (u64, u64) = (10, 60);

/// Three reqwest clients, because the API, uploads and downloads have different time
/// limits. None follows redirects: a redirect must never carry the API token to
/// another place, and a presigned URL is valid only as it was signed.
pub(crate) struct ReqwestTransport {
    api: reqwest::Client,
    storage: reqwest::Client,
    download: reqwest::Client,
}

impl ReqwestTransport {
    pub(crate) fn new() -> Result<Self, Error> {
        Self::stalling_after(Duration::from_secs(DOWNLOAD_TIME_LIMITS.1))
    }

    /// The transport with another limit on a download's silence, so a test need not wait a minute.
    pub(crate) fn stalling_after(stall: Duration) -> Result<Self, Error> {
        let build = |connect: u64, limit: fn(reqwest::ClientBuilder, Duration) -> reqwest::ClientBuilder, time| {
            let builder = reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .connect_timeout(Duration::from_secs(connect))
                .user_agent(concat!("lakeview-rust-sdk/", env!("CARGO_PKG_VERSION")));
            limit(builder, time).build().map_err(|e| Error::Transport { message: describe(&e), trace_id: None })
        };
        let whole = |seconds| Duration::from_secs(seconds);
        Ok(Self {
            api: build(API_TIME_LIMITS.0, reqwest::ClientBuilder::timeout, whole(API_TIME_LIMITS.1))?,
            storage: build(STORAGE_TIME_LIMITS.0, reqwest::ClientBuilder::timeout, whole(STORAGE_TIME_LIMITS.1))?,
            download: build(DOWNLOAD_TIME_LIMITS.0, reqwest::ClientBuilder::read_timeout, stall)?,
        })
    }
}

/// A reqwest error without its URL, which for storage holds the credential.
fn describe(error: &reqwest::Error) -> String {
    let mut message = error.to_string();
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        message.push_str(": ");
        message.push_str(&cause.to_string());
        source = cause.source();
    }
    message
}

struct ReqwestBody(reqwest::Response);

impl Body for ReqwestBody {
    fn chunk(&mut self) -> BoxFuture<'_, Result<Option<Vec<u8>>, NoAnswer>> {
        Box::pin(async move {
            let chunk = self.0.chunk().await.map_err(|e| NoAnswer(describe(&e.without_url())))?;
            Ok(chunk.map(|bytes| bytes.to_vec()))
        })
    }
}

impl Transport for ReqwestTransport {
    fn send(&self, request: HttpRequest) -> BoxFuture<'_, Result<HttpResponse, NoAnswer>> {
        Box::pin(async move {
            let client = match request.target {
                Target::Api => &self.api,
                Target::Storage => &self.storage,
                Target::Download => &self.download,
            };
            let method = reqwest::Method::from_bytes(request.method.as_bytes()).map_err(|e| NoAnswer(e.to_string()))?;
            let mut builder = client.request(method, &request.url);
            for (name, value) in &request.headers {
                builder = builder.header(*name, value);
            }
            if let Some(body) = request.body {
                builder = builder.body(body);
            }
            let response = builder.send().await.map_err(|e| NoAnswer(describe(&e.without_url())))?;
            let headers = response
                .headers()
                .iter()
                .filter_map(|(name, value)| Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned())))
                .collect();
            Ok(HttpResponse { status: response.status().as_u16(), headers, body: Box::new(ReqwestBody(response)) })
        })
    }
}

pub(crate) enum ApiBody {
    Json(Value),
    /// A `multipart/form-data` body with its boundary.
    Multipart(String, Vec<u8>),
}

/// One call to the API, before retries.
pub(crate) struct ApiRequest {
    pub method: &'static str,
    /// The path under the API address, its parameters already encoded.
    pub path: String,
    pub query: Vec<(String, String)>,
    pub body: Option<ApiBody>,
    pub dry_run: bool,
    /// The caller's own idempotency key, sent in place of a fresh one.
    pub idempotency_key: Option<String>,
}

impl ApiRequest {
    pub(crate) fn new(method: &'static str, path: String) -> Self {
        Self { method, path, query: Vec::new(), body: None, dry_run: false, idempotency_key: None }
    }

    pub(crate) fn query(mut self, mut query: Vec<(String, String)>) -> Self {
        self.query.append(&mut query);
        self
    }

    pub(crate) fn json(mut self, body: Value) -> Self {
        self.body = Some(ApiBody::Json(body));
        self
    }

    pub(crate) fn multipart(mut self, boundary: String, body: Vec<u8>) -> Self {
        self.body = Some(ApiBody::Multipart(boundary, body));
        self
    }

    /// Asks the API what the write would cost, and to change nothing.
    pub(crate) fn dry_run(mut self) -> Self {
        self.dry_run = true;
        self
    }

    pub(crate) fn idempotency_key(mut self, key: &str) -> Self {
        self.idempotency_key = Some(key.to_owned());
        self
    }

    /// Refuses what cannot be sent as the caller meant it, before anything is sent.
    fn check(&self) -> Result<(), Error> {
        // An empty id would turn a call on one resource into the call on the whole list.
        // The URL parser resolves `.` and `..` away, so the request would reach another endpoint.
        if self.path.split('/').skip(1).any(|segment| matches!(segment, "" | "." | "..")) {
            return Err(Error::InvalidArgument("an id cannot be empty, `.` or `..`".to_owned()));
        }
        // Found here, not by the HTTP client, where it would look like a network failure and be tried three times.
        let sendable = |key: &String| !key.is_empty() && key.chars().all(|c| c.is_ascii_graphic());
        if !self.idempotency_key.as_ref().is_none_or(sendable) {
            return Err(Error::InvalidArgument(
                "the idempotency key is empty or has a character that cannot be sent in a header".to_owned(),
            ));
        }
        Ok(())
    }

    pub(crate) fn url(&self, base: &str) -> String {
        let mut url = format!("{base}{}", self.path);
        for (index, (name, value)) in self.query.iter().enumerate() {
            url.push(if index == 0 { '?' } else { '&' });
            url.push_str(&crate::wire::enc(name));
            url.push('=');
            url.push_str(&crate::wire::enc(value));
        }
        url
    }
}

/// A 2xx answer of the API.
#[derive(Debug)]
pub(crate) struct ApiResponse {
    pub status: u16,
    /// `Null` when the body is empty or not JSON.
    pub body: Value,
}

impl ApiResponse {
    fn read<T>(&self, result: Result<T, WireError>) -> Result<T, Error> {
        result.map_err(|e| match e.missing {
            true => Error::MissingField { field: e.field, status: self.status },
            false => Error::InvalidField { field: e.field, status: self.status },
        })
    }

    fn included(&self) -> &[Value] {
        self.body.get("included").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default()
    }

    /// The document's `meta`.
    pub(crate) fn meta(&self) -> Option<&crate::wire::Obj> {
        self.body.get("meta").and_then(Value::as_object)
    }

    fn data(&self) -> Result<&Value, Error> {
        match self.body.get("data") {
            None | Some(Value::Null) => Err(self.no_data()),
            Some(data) => Ok(data),
        }
    }

    fn no_data(&self) -> Error {
        Error::MissingField { field: "data".to_owned(), status: self.status }
    }

    /// The resource in `data`.
    pub(crate) fn one<T: FromWire>(&self) -> Result<T, Error> {
        let doc = Doc { included: self.included(), meta: self.meta() };
        self.read(T::from_wire(self.data()?, &doc))
    }

    /// The raw resources in `data`. A `data` that is no list is a missing list.
    pub(crate) fn items(&self) -> Result<&[Value], Error> {
        self.data()?.as_array().map(Vec::as_slice).ok_or_else(|| self.no_data())
    }

    /// One resource of a list. The document's `meta` belongs to the list, not to it.
    pub(crate) fn item<T: FromWire>(&self, item: &Value) -> Result<T, Error> {
        self.read(T::from_wire(item, &Doc { included: self.included(), meta: None }))
    }

    /// The resources in `data`.
    pub(crate) fn many<T: FromWire>(&self) -> Result<Vec<T>, Error> {
        self.items()?.iter().map(|item| self.item(item)).collect()
    }

    /// A document that is the model itself, with no `data` around it.
    pub(crate) fn whole<T: FromWire>(&self) -> Result<T, Error> {
        self.read(T::from_wire(&self.body, &Doc::none()))
    }

    /// The estimate of a dry run, from `meta.cost`.
    pub(crate) fn cost(&self) -> Result<OperationCost, Error> {
        let empty = crate::wire::Obj::new();
        self.read(crate::wire::req(self.meta().unwrap_or(&empty), "cost"))
    }
}

/// The wait before try 2 and before try 3 of an API request.
const API_BACKOFF: [Duration; 2] = [Duration::from_millis(250), Duration::from_millis(500)];
/// The same for a storage request.
const STORAGE_BACKOFF: [Duration; 2] = [Duration::from_millis(100), Duration::from_millis(200)];
const MAX_TRIES: usize = 3;

/// A random extra of up to one second, so many clients told to wait the same time
/// do not all come back at the same moment.
pub(crate) fn jitter() -> Duration {
    let mut bytes = [0u8; 2];
    // Without randomness the wait is simply not spread out.
    let _ = getrandom::fill(&mut bytes);
    Duration::from_millis(u64::from(u16::from_le_bytes(bytes)) % 1000)
}

/// A random UUID (version 4) for an `Idempotency-Key`.
fn idempotency_key() -> Result<String, Error> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(|e| Error::Transport {
        message: format!("no random bytes for the idempotency key: {e}"),
        trace_id: None,
    })?;
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(format!("{}-{}-{}-{}-{}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32]))
}

async fn read_all(body: &mut dyn Body) -> Result<Vec<u8>, NoAnswer> {
    let mut bytes = Vec::new();
    while let Some(chunk) = body.chunk().await? {
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

pub(crate) struct Connection {
    pub base_url: String,
    pub token: crate::Secret,
    pub transport: Box<dyn Transport>,
    pub sleeper: Box<dyn Sleeper>,
}

impl Connection {
    /// Sends an API request, trying up to three times. Every try of a write carries
    /// the same idempotency key, so a retry after a lost answer cannot do it twice.
    ///
    /// `trace_id` is the caller's; without one the request gets a fresh one. Every
    /// try carries the same id, so the tries can be found together in the logs.
    pub(crate) async fn send(&self, request: ApiRequest, trace_id: Option<&str>) -> Result<ApiResponse, Error> {
        request.check()?;
        let trace_id = trace_id.map_or_else(crate::trace::ulid, str::to_owned);
        let key = match &request.idempotency_key {
            Some(own) => Some(own.clone()),
            None if request.method == "GET" => None,
            None => Some(idempotency_key()?),
        };
        let url = request.url(&self.base_url);
        let mut tries = 0;
        loop {
            tries += 1;
            let mut headers = vec![("Accept", "application/vnd.api+json".to_owned()), ("X-Trace-Id", trace_id.clone())];
            // A client without a token, for a call that needs none, sends no half-made header.
            if !self.token.expose().is_empty() {
                headers.push(("Authorization", format!("Bearer {}", self.token.expose())));
            }
            if let Some(key) = &key {
                headers.push(("Idempotency-Key", key.clone()));
            }
            if request.dry_run {
                headers.push(("Prefer", "dry-run".to_owned()));
            }
            let body = match &request.body {
                Some(ApiBody::Json(json)) => {
                    headers.push(("Content-Type", "application/json".to_owned()));
                    Some(json.to_string().into_bytes())
                }
                Some(ApiBody::Multipart(boundary, bytes)) => {
                    headers.push(("Content-Type", format!("multipart/form-data; boundary={boundary}")));
                    Some(bytes.clone())
                }
                None => None,
            };
            let sent = HttpRequest { target: Target::Api, method: request.method, url: url.clone(), headers, body };
            let answer = match self.transport.send(sent).await {
                Ok(mut response) => read_all(response.body.as_mut()).await.map(|bytes| (response, bytes)),
                Err(e) => Err(e),
            };
            let wait = match answer {
                Ok((response, bytes)) => {
                    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
                    if (200..300).contains(&response.status) {
                        return Ok(ApiResponse { status: response.status, body });
                    }
                    let error = ApiError::from_answer(response.status, response.header("retry-after"), &body)
                        .traced(response.header("x-trace-id").unwrap_or(&trace_id));
                    if !error.retryable || tries == MAX_TRIES {
                        return Err(Error::Api(Box::new(error)));
                    }
                    let asked = error.retry_after_seconds.map(|s| Duration::from_secs(u64::from(s)) + jitter());
                    API_BACKOFF[tries - 1] + asked.unwrap_or_default()
                }
                Err(NoAnswer(message)) if tries == MAX_TRIES => {
                    return Err(Error::Transport { message, trace_id: Some(trace_id) })
                }
                Err(_) => API_BACKOFF[tries - 1],
            };
            self.sleeper.sleep(wait).await;
        }
    }

    /// Sends a request to a presigned storage URL, trying up to three times: again
    /// after no answer, a 5xx, a 408, a 429, or a download that stopped short. The
    /// API token is never sent here.
    pub(crate) async fn storage(&self, url: &str, job: StorageJob<'_>) -> Result<StorageDone, Error> {
        let failed = |status| Error::Storage { status, url: without_query(url).to_owned() };
        let mut tries = 0;
        loop {
            tries += 1;
            let (target, method, headers, body) = match job {
                StorageJob::Put(bytes) => {
                    let headers = vec![("Content-Type", "application/octet-stream".to_owned())];
                    (Target::Storage, "PUT", headers, Some(bytes.to_vec()))
                }
                StorageJob::Download(_) => (Target::Download, "GET", Vec::new(), None),
            };
            let sent = HttpRequest { target, method, url: url.to_owned(), headers, body };
            let status = match self.transport.send(sent).await {
                Ok(mut response) if (200..300).contains(&response.status) => match job {
                    // Without an ETag the part cannot be named when the upload is finalized.
                    StorageJob::Put(_) => match response.header("etag") {
                        Some(etag) => return Ok(StorageDone { etag: Some(etag.to_owned()), bytes: 0 }),
                        None => return Err(failed(Some(response.status))),
                    },
                    StorageJob::Download(path) => match save(&mut response, path).await? {
                        Some(bytes) => return Ok(StorageDone { etag: None, bytes }),
                        // The status was fine and the body was not, so there is no status to blame.
                        None => None,
                    },
                },
                Ok(response) if response.status >= 500 || matches!(response.status, 408 | 429) => Some(response.status),
                Ok(response) => return Err(failed(Some(response.status))),
                Err(_) => None,
            };
            if tries == MAX_TRIES {
                return Err(failed(status));
            }
            self.sleeper.sleep(STORAGE_BACKOFF[tries - 1]).await;
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum StorageJob<'a> {
    /// Upload these bytes; the answer's `ETag` comes back.
    Put(&'a [u8]),
    /// Write the answer's body to this file; its size comes back.
    Download(&'a std::path::Path),
}

pub(crate) struct StorageDone {
    pub etag: Option<String>,
    pub bytes: u64,
}

/// Writes a body to a file. `None` when it stopped before its `Content-Length`.
async fn save(response: &mut HttpResponse, path: &std::path::Path) -> Result<Option<u64>, Error> {
    use tokio::io::AsyncWriteExt;
    let expected = response.header("content-length").and_then(|length| length.parse::<u64>().ok());
    let mut file = tokio::fs::File::create(path).await?;
    let mut written = 0u64;
    loop {
        match response.body.chunk().await {
            Ok(Some(chunk)) => {
                file.write_all(&chunk).await?;
                written += chunk.len() as u64;
            }
            Ok(None) => break,
            Err(_) => return Ok(None),
        }
    }
    file.flush().await?;
    Ok(expected.is_none_or(|expected| expected == written).then_some(written))
}

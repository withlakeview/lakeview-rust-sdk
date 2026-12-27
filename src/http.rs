//! Sending requests: the transport, the API's retry rules and storage's own.

use crate::error::ApiError;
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
}

pub(crate) struct HttpRequest {
    pub target: Target,
    pub method: &'static str,
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<Vec<u8>>,
    /// The time for the whole answer, when it is not the target's usual one.
    pub time_limit: Option<Duration>,
}

pub(crate) struct HttpResponse {
    pub status: u16,
    /// Names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub(crate) fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }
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
/// For the whole answer to an API request that carries a file: the file has to travel,
/// and Lakeview may check it before it answers.
const API_FILE_TIME_LIMIT: Duration = Duration::from_secs(300);
/// For the whole answer to a call that finishes an upload: Lakeview answers it when storage
/// has put the parts together, which it waits up to 25 seconds for.
const API_FINISH_TIME_LIMIT: Duration = Duration::from_secs(30);
/// Seconds to connect to storage, and for the whole upload of a part.
pub(crate) const STORAGE_TIME_LIMITS: (u64, u64) = (10, 300);
/// Two reqwest clients, because the API and part uploads have different time
/// limits. Neither follows redirects: a redirect must never carry the API token to
/// another place, and a presigned URL is valid only as it was signed.
pub(crate) struct ReqwestTransport {
    api: reqwest::Client,
    storage: reqwest::Client,
}

impl ReqwestTransport {
    pub(crate) fn new() -> Result<Self, Error> {
        let build = |(connect, whole): (u64, u64)| {
            reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .connect_timeout(Duration::from_secs(connect))
                .timeout(Duration::from_secs(whole))
                .user_agent(concat!("lakeview-rust-sdk/", env!("CARGO_PKG_VERSION")))
                .build()
                .map_err(|e| Error::Transport { message: describe(&e) })
        };
        Ok(Self { api: build(API_TIME_LIMITS)?, storage: build(STORAGE_TIME_LIMITS)? })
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

impl Transport for ReqwestTransport {
    fn send(&self, request: HttpRequest) -> BoxFuture<'_, Result<HttpResponse, NoAnswer>> {
        Box::pin(async move {
            let client = match request.target {
                Target::Api => &self.api,
                Target::Storage => &self.storage,
            };
            let method = reqwest::Method::from_bytes(request.method.as_bytes()).map_err(|e| NoAnswer(e.to_string()))?;
            let mut builder = client.request(method, &request.url);
            for (name, value) in &request.headers {
                builder = builder.header(*name, value);
            }
            if let Some(body) = request.body {
                builder = builder.body(body);
            }
            if let Some(limit) = request.time_limit {
                builder = builder.timeout(limit);
            }
            let response = builder.send().await.map_err(|e| NoAnswer(describe(&e.without_url())))?;
            let headers = response
                .headers()
                .iter()
                .filter_map(|(name, value)| Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned())))
                .collect();
            let status = response.status().as_u16();
            let body = response.bytes().await.map_err(|e| NoAnswer(describe(&e.without_url())))?.to_vec();
            Ok(HttpResponse { status, headers, body })
        })
    }
}

pub(crate) enum ApiBody {
    Json(Value),
    Multipart(Form),
}

/// A file sent in a `multipart/form-data` body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilePart {
    /// The file's name. The API reads the file's kind from its ending.
    pub name: String,
    /// The file's content.
    pub bytes: Vec<u8>,
}

impl FilePart {
    /// A file with this name and content.
    pub fn new(name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self { name: name.into(), bytes: bytes.into() }
    }
}

/// A `multipart/form-data` body: its boundary and the parts written so far.
pub(crate) struct Form {
    boundary: String,
    body: Vec<u8>,
}

impl Form {
    pub(crate) fn new() -> Self {
        // Random, so no file's content can hold the line that ends a part.
        let boundary = format!("lakeview-{}", random_hex::<16>().unwrap_or_default());
        Self { boundary, body: Vec::new() }
    }

    pub(crate) fn text(&mut self, name: &str, value: &dyn std::fmt::Display) {
        let part = format!("--{}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n", self.boundary);
        self.body.extend_from_slice(part.as_bytes());
    }

    pub(crate) fn file(&mut self, name: &str, file: &FilePart) {
        // A quote or line break in the file's name would end the header early.
        let file_name: String =
            file.name.chars().map(|c| if matches!(c, '"' | '\r' | '\n') { '_' } else { c }).collect();
        let head = format!(
            "--{}\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{file_name}\"\r\nContent-Type: application/octet-stream\r\n\r\n",
            self.boundary
        );
        self.body.extend_from_slice(head.as_bytes());
        self.body.extend_from_slice(&file.bytes);
        self.body.extend_from_slice(b"\r\n");
    }
}

/// One call to the API, before retries.
pub(crate) struct ApiRequest {
    pub method: &'static str,
    /// The path under the API address, its parameters already encoded.
    pub path: String,
    pub query: Vec<(String, String)>,
    pub body: Option<ApiBody>,
    pub dry_run: bool,
}

impl ApiRequest {
    pub(crate) fn new(method: &'static str, path: String) -> Self {
        Self { method, path, query: Vec::new(), body: None, dry_run: false }
    }

    pub(crate) fn query(mut self, mut query: Vec<(String, String)>) -> Self {
        self.query.append(&mut query);
        self
    }

    pub(crate) fn json(mut self, body: Value) -> Self {
        self.body = Some(ApiBody::Json(body));
        self
    }

    pub(crate) fn multipart(mut self, form: Form) -> Self {
        self.body = Some(ApiBody::Multipart(form));
        self
    }

    /// Asks the API what the write would cost, and to change nothing.
    pub(crate) fn dry_run(mut self) -> Self {
        self.dry_run = true;
        self
    }

    /// The time for the whole answer, when it is not the API's usual one.
    fn time_limit(&self) -> Option<Duration> {
        let finishes_upload =
            self.method == "POST" && (self.path.ends_with("/finalize") || self.path.ends_with("/replace-source"));
        match self.body {
            Some(ApiBody::Multipart(_)) => Some(API_FILE_TIME_LIMIT),
            _ if finishes_upload => Some(API_FINISH_TIME_LIMIT),
            _ => None,
        }
    }

    /// Refuses what cannot be sent as the caller meant it, before anything is sent.
    fn check(&self) -> Result<(), Error> {
        // An empty id would turn a call on one resource into the call on the whole list.
        // The URL parser resolves `.` and `..` away, so the request would reach another endpoint.
        if self.path.split('/').skip(1).any(|segment| matches!(segment, "" | "." | "..")) {
            return Err(Error::InvalidArgument("an id cannot be empty, `.` or `..`".to_owned()));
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
        self.read(T::from_wire(self.data()?, &Doc { included: self.included() }))
    }

    /// The raw resources in `data`. A `data` that is no list is a missing list.
    pub(crate) fn items(&self) -> Result<&[Value], Error> {
        self.data()?.as_array().map(Vec::as_slice).ok_or_else(|| self.no_data())
    }

    /// One resource of a list.
    pub(crate) fn item<T: FromWire>(&self, item: &Value) -> Result<T, Error> {
        self.read(T::from_wire(item, &Doc { included: self.included() }))
    }

    /// The resources in `data`.
    pub(crate) fn many<T: FromWire>(&self) -> Result<Vec<T>, Error> {
        self.items()?.iter().map(|item| self.item(item)).collect()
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
    let hex = random_hex::<16>()?;
    // The two fixed digits of a version 4 UUID.
    let hex = format!("{}4{}8{}", &hex[0..12], &hex[13..16], &hex[17..32]);
    Ok(format!("{}-{}-{}-{}-{}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32]))
}

/// `N` random bytes as lower-case hex.
fn random_hex<const N: usize>() -> Result<String, Error> {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).map_err(|e| Error::Transport { message: format!("no random bytes: {e}") })?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

pub(crate) struct Connection {
    pub base_url: String,
    pub token: crate::Secret,
    pub transport: Box<dyn Transport>,
    pub sleeper: Box<dyn Sleeper>,
}

impl Connection {
    /// Sends an API request, trying up to three times. Every try of a write carries
    /// the same idempotency key, the caller's own or a new one, so a retry after a lost
    /// answer cannot do it twice.
    pub(crate) async fn send(&self, request: ApiRequest, own_key: Option<&str>) -> Result<ApiResponse, Error> {
        request.check()?;
        let key = match own_key {
            _ if request.method == "GET" => None,
            Some(own) => Some(own.to_owned()),
            None => Some(idempotency_key()?),
        };
        let url = request.url(&self.base_url);
        let mut tries = 0;
        loop {
            tries += 1;
            let mut headers = vec![("Accept", "application/vnd.api+json".to_owned())];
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
                Some(ApiBody::Multipart(form)) => {
                    headers.push(("Content-Type", format!("multipart/form-data; boundary={}", form.boundary)));
                    let mut bytes = form.body.clone();
                    bytes.extend_from_slice(format!("--{}--\r\n", form.boundary).as_bytes());
                    Some(bytes)
                }
                None => None,
            };
            let sent = HttpRequest {
                target: Target::Api,
                method: request.method,
                url: url.clone(),
                headers,
                body,
                time_limit: request.time_limit(),
            };
            let wait = match self.transport.send(sent).await {
                Ok(response) => {
                    let body = serde_json::from_slice(&response.body).unwrap_or(Value::Null);
                    if (200..300).contains(&response.status) {
                        return Ok(ApiResponse { status: response.status, body });
                    }
                    let error = ApiError::from_answer(response.status, response.header("retry-after"), &body)
                        .traced(response.header("x-trace-id"));
                    if !error.retryable || tries == MAX_TRIES {
                        return Err(Error::Api(Box::new(error)));
                    }
                    let asked = error.retry_after_seconds.map(|s| Duration::from_secs(u64::from(s)) + jitter());
                    API_BACKOFF[tries - 1] + asked.unwrap_or_default()
                }
                Err(NoAnswer(message)) if tries == MAX_TRIES => return Err(Error::Transport { message }),
                Err(_) => API_BACKOFF[tries - 1],
            };
            self.sleeper.sleep(wait).await;
        }
    }

    /// Uploads one part to a presigned storage URL and returns the answer's `ETag`.
    /// Tries up to three times: again after no answer, a 5xx, a 408 or a 429. The
    /// API token is never sent here.
    pub(crate) async fn put_part(&self, url: &str, bytes: &[u8]) -> Result<String, Error> {
        let failed = |status| Error::Storage { status, url: without_query(url).to_owned() };
        let mut tries = 0;
        loop {
            tries += 1;
            let headers = vec![("Content-Type", "application/octet-stream".to_owned())];
            let body = Some(bytes.to_vec());
            let sent = HttpRequest {
                target: Target::Storage,
                method: "PUT",
                url: url.to_owned(),
                headers,
                body,
                time_limit: None,
            };
            let status = match self.transport.send(sent).await {
                // Without an ETag the part cannot be named when the upload is finalized.
                Ok(response) if (200..300).contains(&response.status) => match response.header("etag") {
                    Some(etag) => return Ok(etag.to_owned()),
                    None => return Err(failed(Some(response.status))),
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

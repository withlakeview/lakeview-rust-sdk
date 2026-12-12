//! The client: where the API is, the token, and the connection every call shares.

use crate::http::{ApiRequest, ApiResponse, Connection, ReqwestTransport, Sleeper, TokioSleeper, Transport};
use crate::{Error, Secret};
use std::fmt;
use std::sync::Arc;

/// The API address used unless [`ClientBuilder::base_url`] sets another.
pub const DEFAULT_BASE_URL: &str = "https://withlakeview.com/api/v1";

/// A Lakeview API client. Cloning is cheap, and the clones share one connection pool.
///
/// ```no_run
/// # async fn run() -> Result<(), lakeview::Error> {
/// let token = std::env::var("LAKEVIEW_API_TOKEN").expect("set LAKEVIEW_API_TOKEN to your API token");
/// let lakeview = lakeview::Client::new(token)?;
/// let video = lakeview.videos().get("01jq8z5k3v9x2m4n6p8r0t1w3y").await?;
/// println!("{}", video.title);
/// # Ok(())
/// # }
/// ```
///
/// # Retries
///
/// A request is sent up to 3 times: again when the server marks the error as
/// retryable (a 429 or a 5xx when it says nothing), and again when no answer arrives.
/// The client waits 250 ms before the second try and 500 ms before the third, plus
/// the time the server asks for, at most 300 seconds. Only the last failure is
/// returned. Every write sends one idempotency key for all its tries, and two
/// separate calls never share a key.
///
/// # Time limits
///
/// The client allows 3 seconds to connect to the API and 8 seconds for its answer.
/// The upload of one part may take 300 seconds. An export download has no limit on
/// the whole transfer: it fails, and is tried again, when no byte arrives for 60
/// seconds.
#[derive(Clone)]
pub struct Client {
    pub(crate) connection: Arc<Connection>,
    trace_id: Option<String>,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("base_url", &self.connection.base_url)
            .field("token", &self.connection.token)
            .finish()
    }
}

impl Client {
    /// A client for `https://withlakeview.com/api/v1` with this API token.
    pub fn new(token: impl Into<String>) -> Result<Self, Error> {
        Self::builder(token).build()
    }

    /// Starts a client with this API token, to set more before building it.
    pub fn builder(token: impl Into<String>) -> ClientBuilder {
        ClientBuilder { token: Secret::new(token), base_url: DEFAULT_BASE_URL.to_owned() }
    }

    /// The API address this client talks to.
    pub fn base_url(&self) -> &str {
        &self.connection.base_url
    }

    pub(crate) async fn send(&self, request: ApiRequest) -> Result<ApiResponse, Error> {
        self.connection.send(request, self.trace_id.as_deref()).await
    }

    /// A client whose requests all carry this `X-Trace-Id`, so one action can be
    /// followed across your logs and Lakeview's. The id must be a ULID. Lakeview would
    /// replace any other id with its own, and your logs would name a request that never
    /// arrived, so any other id is refused as [`Error::InvalidArgument`].
    ///
    /// A blank id is the same as none: each call gets a fresh ULID. Either way the id
    /// of a failed request is in [`Error::trace_id`].
    ///
    /// ```no_run
    /// # async fn run(lakeview: lakeview::Client) -> Result<(), lakeview::Error> {
    /// let video = lakeview.with_trace_id("01JQ8Z5K3V9X2M4N6P8R0T1W3Y")?.videos().get("vid-1").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn with_trace_id(&self, trace_id: impl AsRef<str>) -> Result<Self, Error> {
        let trace_id = trace_id.as_ref().trim();
        if !trace_id.is_empty() && !crate::trace::is_ulid(trace_id) {
            return Err(Error::InvalidArgument("the trace id is not a ULID".to_owned()));
        }
        let trace_id = Some(trace_id.to_owned()).filter(|id| !id.is_empty());
        Ok(Self { connection: self.connection.clone(), trace_id })
    }

    /// This client with a trace id fixed, for a call that sends several requests:
    /// the caller's id, or else one fresh id for the whole call.
    pub(crate) fn traced(&self) -> Self {
        let trace_id = self.trace_id.clone().unwrap_or_else(crate::trace::ulid);
        Self { connection: self.connection.clone(), trace_id: Some(trace_id) }
    }

    /// A client over a transport and a sleep the tests control.
    #[cfg(test)]
    pub(crate) fn over(base_url: &str, token: &str, transport: Box<dyn Transport>, sleeper: Box<dyn Sleeper>) -> Self {
        Self::assemble(base_url.to_owned(), Secret::new(token), transport, sleeper)
    }

    /// A client over the real transport, with a short limit on a download's silence.
    #[cfg(test)]
    pub(crate) fn stalling_after(base_url: &str, token: &str, stall: std::time::Duration) -> Self {
        let transport = ReqwestTransport::stalling_after(stall).expect("the HTTP client can start");
        Self::assemble(base_url.to_owned(), Secret::new(token), Box::new(transport), Box::new(TokioSleeper))
    }

    fn assemble(base_url: String, token: Secret, transport: Box<dyn Transport>, sleeper: Box<dyn Sleeper>) -> Self {
        Self { connection: Arc::new(Connection { base_url, token, transport, sleeper }), trace_id: None }
    }
}

/// Builds a [`Client`]; made by [`Client::builder`].
#[derive(Debug, Clone)]
pub struct ClientBuilder {
    token: Secret,
    base_url: String,
}

impl ClientBuilder {
    /// The API address, up to and including `/api/v1`. A trailing `/` is dropped.
    #[must_use]
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_owned();
        self
    }

    /// Builds the client. Fails when the HTTP client cannot start, when the address is
    /// not an `http` or `https` URL, or when the token cannot be sent in a header.
    pub fn build(self) -> Result<Client, Error> {
        if !self.base_url.starts_with("https://") && !self.base_url.starts_with("http://") {
            return Err(Error::InvalidArgument("the API address must start with https:// or http://".to_owned()));
        }
        if reqwest::Url::parse(&self.base_url).is_err() {
            return Err(Error::InvalidArgument("the API address is not a URL".to_owned()));
        }
        // Found here, not on the first request, where it would look like a network failure.
        // A line break left over from reading a token file is the usual cause.
        if !self.token.expose().chars().all(|c| c.is_ascii_graphic()) {
            return Err(Error::InvalidArgument(
                "the API token has a space, a line break or a character that cannot be sent in a header".to_owned(),
            ));
        }
        Ok(Client::assemble(self.base_url, self.token, Box::new(ReqwestTransport::new()?), Box::new(TokioSleeper)))
    }
}

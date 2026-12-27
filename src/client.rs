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
/// separate calls never share a key, unless you give one with
/// [`with_idempotency_key`](Client::with_idempotency_key).
///
/// # Time limits
///
/// The client allows 3 seconds to connect to the API and 8 seconds for its answer,
/// 30 seconds when the call finalizes an upload or replaces a Video's Source, or 300
/// seconds when the request carries a file. Each try has this time. To give a whole call less, wrap it in
/// `tokio::time::timeout`; Lakeview can take 25 seconds to finalize a large file, and
/// may still finish the upload after you stop waiting.
/// The upload of one part may take 300 seconds.
#[derive(Clone)]
pub struct Client {
    pub(crate) connection: Arc<Connection>,
    /// The caller's own key for a write, checked already.
    pub(crate) idempotency_key: Option<Arc<str>>,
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

    /// This client with a key of your own for a write, in place of the one the SDK makes
    /// for each call. Make the same call with the same key again, from another process
    /// too, and Lakeview does not apply it twice.
    ///
    /// ```no_run
    /// # async fn run(lakeview: lakeview::Client, video_id: &str) -> Result<(), lakeview::Error> {
    /// lakeview.with_idempotency_key(format!("remove-{video_id}"))?.videos().delete(video_id).await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// Use the client it returns for one write: two different ones cannot share a key. An
    /// upload in parts is more than one write, so it takes none. A read ignores the key, and
    /// so do the few writes that Lakeview reads no key for, such as making a test account.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidArgument`] when the key is not 1 to 255 printable ASCII characters.
    pub fn with_idempotency_key(&self, key: impl Into<String>) -> Result<Self, Error> {
        let key = key.into();
        if key.len() > 255 || key.trim().is_empty() || !key.bytes().all(|b| matches!(b, b' '..=b'~')) {
            return Err(Error::InvalidArgument("an idempotency key is 1 to 255 printable ASCII characters".to_owned()));
        }
        Ok(Self { connection: Arc::clone(&self.connection), idempotency_key: Some(key.into()) })
    }

    pub(crate) async fn send(&self, request: ApiRequest) -> Result<ApiResponse, Error> {
        self.connection.send(request, self.idempotency_key.as_deref()).await
    }

    /// A client over a transport and a sleep the tests control.
    #[cfg(test)]
    pub(crate) fn over(base_url: &str, token: &str, transport: Box<dyn Transport>, sleeper: Box<dyn Sleeper>) -> Self {
        Self::assemble(base_url.to_owned(), Secret::new(token), transport, sleeper)
    }

    fn assemble(base_url: String, token: Secret, transport: Box<dyn Transport>, sleeper: Box<dyn Sleeper>) -> Self {
        Self { connection: Arc::new(Connection { base_url, token, transport, sleeper }), idempotency_key: None }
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

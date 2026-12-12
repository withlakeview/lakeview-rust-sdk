//! Waiting for an Operation to finish.

use crate::error::clamp_wait;
use crate::generated::models::Operation;
use crate::generated::resources::Operations;
use crate::http::{jitter, ApiRequest, ApiResponse};
use crate::wire::enc;
use crate::{Client, Error};
use serde_json::Value;
use std::time::Duration;

/// How many times an Operation is polled unless the caller says otherwise.
pub const DEFAULT_MAX_POLLS: u32 = 600;

/// The wait between two polls when the API names none.
const DEFAULT_POLL_SECONDS: f64 = 2.0;

impl<'a> Operations<'a> {
    /// The Operation as it is now.
    pub async fn get(&self, operation_id: &str) -> Result<Operation, Error> {
        self.track(operation_id).refresh().await
    }

    /// A handle on one Operation, to wait for it with your own limit on polls.
    pub fn track(&self, operation_id: impl Into<String>) -> TrackedOperation<'a> {
        TrackedOperation { client: self.client, id: operation_id.into(), max_polls: DEFAULT_MAX_POLLS }
    }

    /// Polls the Operation until it has succeeded, and returns it.
    ///
    /// An Operation that ends `failed` or `cancelled` is [`Error::OperationFailed`];
    /// one still running after 600 polls is [`Error::OperationTimedOut`].
    pub async fn wait(&self, operation_id: &str) -> Result<Operation, Error> {
        self.track(operation_id).wait().await
    }
}

/// One Operation to follow; made by [`Operations::track`].
#[derive(Debug, Clone)]
pub struct TrackedOperation<'a> {
    client: &'a Client,
    id: String,
    max_polls: u32,
}

impl TrackedOperation<'_> {
    /// The Operation's id.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// How many times [`wait`](Self::wait) may poll before it gives up. With 0,
    /// `wait` fails with [`Error::InvalidArgument`] and asks the API nothing.
    #[must_use]
    pub fn max_polls(mut self, max_polls: u32) -> Self {
        self.max_polls = max_polls;
        self
    }

    /// The Operation as it is now.
    pub async fn refresh(&self) -> Result<Operation, Error> {
        self.client.send(ApiRequest::new("GET", format!("/operations/{}", enc(&self.id)))).await?.one()
    }

    /// Polls until the Operation has succeeded, and returns it.
    pub async fn wait(&self) -> Result<Operation, Error> {
        poll(self.client, format!("/operations/{}", enc(&self.id)), &self.id, self.max_polls).await?.one()
    }
}

/// Polls an Operation or an Export until it has succeeded, and returns that answer.
/// Both documents have the same `status`, `error` and `poll_after_seconds`.
pub(crate) async fn poll(client: &Client, path: String, id: &str, max_polls: u32) -> Result<ApiResponse, Error> {
    at_least_one_poll(max_polls)?;
    let client = &client.traced();
    let mut last_status = String::new();
    for polled in 1..=max_polls {
        let answer = client.send(ApiRequest::new("GET", path.clone())).await?;
        // Decoding first reports a missing `status` as the missing field it is.
        let operation: Polled = answer.one()?;
        match operation.status.as_str() {
            "succeeded" => return Ok(answer),
            "failed" | "cancelled" => {
                return Err(Error::OperationFailed {
                    operation_id: id.to_owned(),
                    operation_type: operation.kind,
                    status: operation.status,
                    error_class: operation.error_class,
                    error_reason: operation.error_reason,
                })
            }
            "queued" | "running" => {}
            _ => {
                return Err(Error::UnexpectedOperationStatus { operation_id: id.to_owned(), status: operation.status })
            }
        }
        last_status = operation.status;
        if polled < max_polls {
            let asked = operation
                .poll_after_seconds
                .or_else(|| answer.meta().and_then(|meta| meta.get("poll_after_seconds")).and_then(Value::as_f64))
                .unwrap_or(DEFAULT_POLL_SECONDS);
            let wait = Duration::from_secs(u64::from(clamp_wait(asked))) + jitter();
            client.connection.sleeper.sleep(wait).await;
        }
    }
    Err(Error::OperationTimedOut { operation_id: id.to_owned(), last_status, max_polls })
}

/// Refuses a limit of no polls. A wait that may never ask the API could only time out.
pub(crate) fn at_least_one_poll(max_polls: u32) -> Result<(), Error> {
    if max_polls == 0 {
        return Err(Error::InvalidArgument("max_polls must be at least 1".to_owned()));
    }
    Ok(())
}

/// The fields of an Operation or Export that polling reads.
struct Polled {
    kind: String,
    status: String,
    error_class: Option<String>,
    error_reason: Option<String>,
    poll_after_seconds: Option<f64>,
}

impl crate::wire::FromWire for Polled {
    fn from_wire(v: &Value, _: &crate::wire::Doc<'_>) -> Result<Self, crate::wire::WireError> {
        use crate::wire::{attributes, object, opt, req};
        let a = attributes(object(v)?);
        let error: Option<crate::wire::Obj> = opt(a, "error")?;
        let text = |key: &str| error.as_ref().and_then(|e| e.get(key)).and_then(Value::as_str).map(str::to_owned);
        Ok(Self {
            kind: req(a, "type")?,
            status: req(a, "status")?,
            error_class: text("class"),
            error_reason: text("reason"),
            poll_after_seconds: opt(a, "poll_after_seconds")?,
        })
    }
}

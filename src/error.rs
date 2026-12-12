//! Everything a call can fail with.

use crate::generated::models::OperationCost;
use crate::wire::{Doc, FromWire};
use serde_json::Value;
use std::fmt;

/// The error of every call in this crate.
///
/// Match on the variant to tell the kinds apart. A variant with fields can gain more
/// in a later version, so a pattern that names fields ends in `..`; for an error answer of the API,
/// match on [`ApiError::kind`]:
///
/// ```
/// # use lakeview::{ApiErrorKind, Error};
/// # fn handle(error: Error) {
/// match error {
///     Error::Api(api) if api.kind == ApiErrorKind::RateLimited => { /* back off */ }
///     Error::Api(api) => eprintln!("{api}"),
///     other => eprintln!("{other}"),
/// }
/// # }
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The API answered with an error.
    #[error(transparent)]
    Api(Box<ApiError>),

    /// A successful answer left out, or sent as null, a field the API always sends.
    #[error("the API's answer (HTTP {status}) has no `{field}`, a field it always sends")]
    #[non_exhaustive]
    MissingField {
        /// The field's name, without its parents.
        field: String,
        /// The HTTP status of the answer.
        status: u16,
    },

    /// A successful answer has a field of another type than the API documents.
    #[error("the API's answer (HTTP {status}) has a `{field}` of an unexpected type")]
    #[non_exhaustive]
    InvalidField {
        /// The field's name, without its parents.
        field: String,
        /// The HTTP status of the answer.
        status: u16,
    },

    /// A list could not be read whole, because it changed while it was read or the
    /// API's paging did not add up.
    #[error("the list could not be read whole: {message}")]
    #[non_exhaustive]
    ListPaging {
        /// What went wrong.
        message: String,
        /// Whether reading the list again can succeed.
        retryable: bool,
    },

    /// No answer arrived from the API on any try.
    #[error("no answer from the API: {message}{}", .trace_id.as_ref().map(|id| format!(" (trace id {id})")).unwrap_or_default())]
    #[non_exhaustive]
    Transport {
        /// What the HTTP client reported, without the request's URL or headers.
        message: String,
        /// The `X-Trace-Id` the request was sent with.
        trace_id: Option<String>,
    },

    /// A waited Operation or Export ended `failed` or `cancelled`.
    #[error("{operation_type} {operation_id} ended {status}{}", .error_reason.as_ref().map(|r| format!(": {r}")).unwrap_or_default())]
    #[non_exhaustive]
    OperationFailed {
        /// The Operation's id.
        operation_id: String,
        /// The Operation's `type`, such as `media.transcode`.
        operation_type: String,
        /// `failed` or `cancelled`.
        status: String,
        /// The `class` of the Operation's error, when it has one.
        error_class: Option<String>,
        /// The `reason` of the Operation's error, when it has one.
        error_reason: Option<String>,
    },

    /// A waited Operation or Export was not final after the allowed number of polls.
    #[error("operation {operation_id} was still {last_status} after {max_polls} polls")]
    #[non_exhaustive]
    OperationTimedOut {
        /// The Operation's id.
        operation_id: String,
        /// The status at the last poll.
        last_status: String,
        /// How many polls were allowed.
        max_polls: u32,
    },

    /// An Operation has a status this version of the SDK does not know.
    #[error("operation {operation_id} has the unknown status `{status}`")]
    #[non_exhaustive]
    UnexpectedOperationStatus {
        /// The Operation's id.
        operation_id: String,
        /// The status as the API sent it.
        status: String,
    },

    /// A request to a presigned storage URL failed for good.
    #[error("storage request to {url} failed{}", .status.map(|s| format!(" with HTTP {s}")).unwrap_or_else(|| ": no complete answer".to_owned()))]
    #[non_exhaustive]
    Storage {
        /// The HTTP status, or `None` when no answer arrived or a download stopped
        /// before its end.
        status: Option<u16>,
        /// The URL without its query string, which is the credential.
        url: String,
    },

    /// An export manifest has a key that would write outside the destination folder.
    #[error("the export key `{key}` would write outside the destination folder")]
    #[non_exhaustive]
    UnsafeExportKey {
        /// The key as the manifest has it.
        key: String,
    },

    /// An Export succeeded without a manifest.
    #[error("the export succeeded without a manifest")]
    ExportManifestMissing,

    /// A download URL expired, and the manifest read again no longer lists the object.
    #[error("the export manifest no longer lists `{key}`")]
    #[non_exhaustive]
    ExportKeyDropped {
        /// The key that is gone.
        key: String,
    },

    /// The caller's input cannot work: a missing or empty file, a file ending with no
    /// known content type, a file of another size than its Upload Session, an id that is
    /// empty, `.` or `..`, a trace id that is no ULID, a limit of no polls.
    #[error("{0}")]
    InvalidArgument(String),

    /// Reading or writing a local file failed.
    #[error("file error: {0}")]
    Io(#[from] std::io::Error),
}

impl Error {
    /// Whether doing the same call again can succeed.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Api(api) => api.retryable,
            Self::ListPaging { retryable, .. } => *retryable,
            Self::Transport { .. } => true,
            _ => false,
        }
    }

    /// The API's error answer, when this is one.
    pub fn as_api(&self) -> Option<&ApiError> {
        match self {
            Self::Api(api) => Some(api),
            _ => None,
        }
    }

    /// The trace id of the failed request, when the error came from an API request.
    pub fn trace_id(&self) -> Option<&str> {
        match self {
            Self::Api(api) => api.trace_id.as_deref(),
            Self::Transport { trace_id, .. } => trace_id.as_deref(),
            _ => None,
        }
    }
}

/// An error answer of the API.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ApiError {
    /// What went wrong, from the `code` of the first error in the answer.
    pub kind: ApiErrorKind,
    /// The `code` as sent; empty when the answer has none.
    pub code: String,
    /// The HTTP status.
    pub status: u16,
    /// The group the error belongs to.
    pub category: Option<ErrorCategory>,
    /// A short name for the error.
    pub title: Option<String>,
    /// What went wrong in this request, in plain words.
    pub detail: Option<String>,
    /// The next step to recover.
    pub remediation: Option<String>,
    /// Whether the same request can succeed when sent again.
    pub retryable: bool,
    /// How long the API asks to wait before trying again, between 1 and 300.
    pub retry_after_seconds: Option<u32>,
    /// The documentation page for this code.
    pub docs_url: Option<String>,
    /// The cost estimate, on an error from a quota or a budget.
    pub cost: Option<OperationCost>,
    /// The request's trace id: the answer's `X-Trace-Id` header, or else the id the
    /// request was sent with. Quote it to Lakeview support to have the request found.
    pub trace_id: Option<String>,
    /// Every error of the answer; a failed validation has one for each field.
    pub errors: Vec<ApiErrorEntry>,
}

/// One entry of an error answer.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ApiErrorEntry {
    /// The entry's `code`.
    pub code: Option<String>,
    /// The entry's `title`.
    pub title: Option<String>,
    /// The entry's `detail`.
    pub detail: Option<String>,
    /// A JSON pointer to the request body member at fault.
    pub pointer: Option<String>,
    /// The query parameter at fault.
    pub parameter: Option<String>,
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = self.detail.as_deref().or(self.title.as_deref()).unwrap_or("the API refused the request");
        write!(f, "{what} (HTTP {}", self.status)?;
        if !self.code.is_empty() {
            write!(f, ", {}", self.code)?;
        }
        if let Some(trace_id) = &self.trace_id {
            write!(f, ", trace id {trace_id}")?;
        }
        f.write_str(")")
    }
}

impl std::error::Error for ApiError {}

macro_rules! kinds {
    ($($variant:ident $code:literal $category:ident,)*) => {
        /// The error codes of the API. Each has a category of its own, used when the
        /// answer names none.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum ApiErrorKind {
            $(#[doc = concat!("`", $code, "`")] $variant,)*
            /// A code this version of the SDK does not know, no code, or an answer
            /// that is not an error document.
            Unknown,
        }

        impl ApiErrorKind {
            pub(crate) const ALL: &'static [(&'static str, ApiErrorKind)] = &[$(($code, ApiErrorKind::$variant),)*];

            /// The code as the API writes it; `unknown` for [`ApiErrorKind::Unknown`].
            pub fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $code,)*
                    Self::Unknown => "unknown",
                }
            }

            /// The category of this kind of error.
            pub fn category(&self) -> Option<ErrorCategory> {
                match self {
                    $(Self::$variant => Some(ErrorCategory::$category),)*
                    Self::Unknown => None,
                }
            }
        }
    };
}

kinds! {
    ValidationFailed "validation_failed" InvalidRequest,
    ResourceNotFound "resource_not_found" InvalidRequest,
    MethodNotAllowed "method_not_allowed" InvalidRequest,
    IdempotencyKeyReused "idempotency_key_reused" InvalidRequest,
    IdempotencyConflictInFlight "idempotency_conflict_in_flight" InvalidRequest,
    LiveStreamStateConflict "live_stream_state_conflict" InvalidRequest,
    Conflict "conflict" InvalidRequest,
    RequestRejected "request_rejected" InvalidRequest,
    Forbidden "forbidden" Authorization,
    MissingAbility "missing_ability" Authorization,
    TeamBlocked "team_blocked" Authorization,
    Unauthenticated "unauthenticated" Authentication,
    RateLimited "rate_limited" RateLimit,
    StorageQuotaExceeded "storage_quota_exceeded" Quota,
    FeatureNotOnPlan "feature_not_on_plan" Quota,
    AllowanceExceeded "allowance_exceeded" Quota,
    OverageBudgetExceeded "overage_budget_exceeded" Quota,
    LiveAllowanceExhausted "live_allowance_exhausted" Quota,
    LiveConcurrencyLimitReached "live_concurrency_limit_reached" Quota,
    ProviderBudgetExhausted "provider_budget_exhausted" Provider,
    LiveCapacityUnavailable "live_capacity_unavailable" Provider,
    LiveDisabled "live_disabled" Provider,
    LiveBridgeDispatchFailed "live_bridge_dispatch_failed" Provider,
    ServiceUnavailable "service_unavailable" Server,
    ServerError "server_error" Server,
}

/// The group an API error belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorCategory {
    /// `invalid_request`
    InvalidRequest,
    /// `authentication`
    Authentication,
    /// `authorization`
    Authorization,
    /// `rate_limit`
    RateLimit,
    /// `quota`
    Quota,
    /// `provider`
    Provider,
    /// `server`
    Server,
    /// A category this version of the SDK does not know.
    Other(String),
}

impl ErrorCategory {
    /// The category as the API writes it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::InvalidRequest => "invalid_request",
            Self::Authentication => "authentication",
            Self::Authorization => "authorization",
            Self::RateLimit => "rate_limit",
            Self::Quota => "quota",
            Self::Provider => "provider",
            Self::Server => "server",
            Self::Other(other) => other,
        }
    }

    fn parse(value: &str) -> Self {
        match value {
            "invalid_request" => Self::InvalidRequest,
            "authentication" => Self::Authentication,
            "authorization" => Self::Authorization,
            "rate_limit" => Self::RateLimit,
            "quota" => Self::Quota,
            "provider" => Self::Provider,
            "server" => Self::Server,
            other => Self::Other(other.to_owned()),
        }
    }
}

/// The longest wait the SDK accepts from the API, in seconds.
pub(crate) const MAX_WAIT_SECONDS: f64 = 300.0;

/// A wait the API asked for: rounded up to whole seconds, between 1 and 300.
pub(crate) fn clamp_wait(seconds: f64) -> u32 {
    seconds.ceil().clamp(1.0, MAX_WAIT_SECONDS) as u32
}

impl ApiError {
    /// Builds the error from an error answer. `retry_after` is the `Retry-After` header.
    pub(crate) fn from_answer(status: u16, retry_after: Option<&str>, body: &Value) -> Self {
        let text = |v: Option<&Value>| v.and_then(Value::as_str).map(str::to_owned);
        let entries = body.get("errors").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        let first = entries.first();
        let meta = first.and_then(|e| e.get("meta"));
        let code = text(first.and_then(|e| e.get("code"))).unwrap_or_default();
        let kind =
            ApiErrorKind::ALL.iter().find(|(known, _)| *known == code).map_or(ApiErrorKind::Unknown, |(_, k)| *k);
        let retry_after_seconds = meta
            .and_then(|m| m.get("retry_after_seconds"))
            .and_then(Value::as_f64)
            .or_else(|| retry_after.and_then(|h| h.trim().parse::<f64>().ok()))
            .filter(|seconds| seconds.is_finite())
            .map(clamp_wait);
        Self {
            kind,
            status,
            category: text(meta.and_then(|m| m.get("category")))
                .map(|c| ErrorCategory::parse(&c))
                .or_else(|| kind.category()),
            title: text(first.and_then(|e| e.get("title"))),
            detail: text(first.and_then(|e| e.get("detail"))),
            remediation: text(meta.and_then(|m| m.get("remediation"))),
            retryable: meta
                .and_then(|m| m.get("retryable"))
                .and_then(Value::as_bool)
                .unwrap_or(status == 429 || status >= 500),
            retry_after_seconds,
            docs_url: text(first.and_then(|e| e.get("links")).and_then(|l| l.get("about"))),
            cost: body
                .get("meta")
                .and_then(|m| m.get("cost"))
                .and_then(|cost| OperationCost::from_wire(cost, &Doc::none()).ok()),
            errors: entries
                .iter()
                .map(|e| ApiErrorEntry {
                    code: text(e.get("code")),
                    title: text(e.get("title")),
                    detail: text(e.get("detail")),
                    pointer: text(e.get("source").and_then(|s| s.get("pointer"))),
                    parameter: text(e.get("source").and_then(|s| s.get("parameter"))),
                })
                .collect(),
            code,
            trace_id: None,
        }
    }

    pub(crate) fn traced(mut self, trace_id: &str) -> Self {
        self.trace_id = Some(trace_id.to_owned());
        self
    }
}

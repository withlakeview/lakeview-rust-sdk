// Written by scripts/generate.py from api.json. Do not edit.

/// The error codes of the API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ApiErrorKind {
    /// `validation_failed`
    ValidationFailed,
    /// `unauthenticated`
    Unauthenticated,
    /// `forbidden`
    Forbidden,
    /// `missing_ability`
    MissingAbility,
    /// `team_blocked`
    TeamBlocked,
    /// `resource_not_found`
    ResourceNotFound,
    /// `method_not_allowed`
    MethodNotAllowed,
    /// `conflict`
    Conflict,
    /// `request_rejected`
    RequestRejected,
    /// `rate_limited`
    RateLimited,
    /// `storage_quota_exceeded`
    StorageQuotaExceeded,
    /// `feature_not_on_plan`
    FeatureNotOnPlan,
    /// `provider_budget_exhausted`
    ProviderBudgetExhausted,
    /// `allowance_exceeded`
    AllowanceExceeded,
    /// `overage_budget_exceeded`
    OverageBudgetExceeded,
    /// `overage_limit_reached`
    OverageLimitReached,
    /// `idempotency_key_reused`
    IdempotencyKeyReused,
    /// `idempotency_conflict_in_flight`
    IdempotencyConflictInFlight,
    /// `live_capacity_unavailable`
    LiveCapacityUnavailable,
    /// `live_allowance_exhausted`
    LiveAllowanceExhausted,
    /// `live_concurrency_limit_reached`
    LiveConcurrencyLimitReached,
    /// `live_bridge_dispatch_failed`
    LiveBridgeDispatchFailed,
    /// `live_stream_state_conflict`
    LiveStreamStateConflict,
    /// `live_event_not_live`
    LiveEventNotLive,
    /// `event_file_wrong_type`
    EventFileWrongType,
    /// `event_file_too_large`
    EventFileTooLarge,
    /// `event_file_limit_reached`
    EventFileLimitReached,
    /// `event_file_infected`
    EventFileInfected,
    /// `event_file_check_unavailable`
    EventFileCheckUnavailable,
    /// `upload_size_unverified`
    UploadSizeUnverified,
    /// `service_unavailable`
    ServiceUnavailable,
    /// `server_error`
    ServerError,
    /// A code this version of the SDK does not know, no code, or an answer
    /// that is not an error document.
    Unknown,
}

impl ApiErrorKind {
    /// Every code of the spec with its kind.
    pub(crate) const ALL: &'static [(&'static str, ApiErrorKind)] = &[
        ("validation_failed", ApiErrorKind::ValidationFailed),
        ("unauthenticated", ApiErrorKind::Unauthenticated),
        ("forbidden", ApiErrorKind::Forbidden),
        ("missing_ability", ApiErrorKind::MissingAbility),
        ("team_blocked", ApiErrorKind::TeamBlocked),
        ("resource_not_found", ApiErrorKind::ResourceNotFound),
        ("method_not_allowed", ApiErrorKind::MethodNotAllowed),
        ("conflict", ApiErrorKind::Conflict),
        ("request_rejected", ApiErrorKind::RequestRejected),
        ("rate_limited", ApiErrorKind::RateLimited),
        ("storage_quota_exceeded", ApiErrorKind::StorageQuotaExceeded),
        ("feature_not_on_plan", ApiErrorKind::FeatureNotOnPlan),
        ("provider_budget_exhausted", ApiErrorKind::ProviderBudgetExhausted),
        ("allowance_exceeded", ApiErrorKind::AllowanceExceeded),
        ("overage_budget_exceeded", ApiErrorKind::OverageBudgetExceeded),
        ("overage_limit_reached", ApiErrorKind::OverageLimitReached),
        ("idempotency_key_reused", ApiErrorKind::IdempotencyKeyReused),
        ("idempotency_conflict_in_flight", ApiErrorKind::IdempotencyConflictInFlight),
        ("live_capacity_unavailable", ApiErrorKind::LiveCapacityUnavailable),
        ("live_allowance_exhausted", ApiErrorKind::LiveAllowanceExhausted),
        ("live_concurrency_limit_reached", ApiErrorKind::LiveConcurrencyLimitReached),
        ("live_bridge_dispatch_failed", ApiErrorKind::LiveBridgeDispatchFailed),
        ("live_stream_state_conflict", ApiErrorKind::LiveStreamStateConflict),
        ("live_event_not_live", ApiErrorKind::LiveEventNotLive),
        ("event_file_wrong_type", ApiErrorKind::EventFileWrongType),
        ("event_file_too_large", ApiErrorKind::EventFileTooLarge),
        ("event_file_limit_reached", ApiErrorKind::EventFileLimitReached),
        ("event_file_infected", ApiErrorKind::EventFileInfected),
        ("event_file_check_unavailable", ApiErrorKind::EventFileCheckUnavailable),
        ("upload_size_unverified", ApiErrorKind::UploadSizeUnverified),
        ("service_unavailable", ApiErrorKind::ServiceUnavailable),
        ("server_error", ApiErrorKind::ServerError),
    ];

    /// The code as the API writes it; `unknown` for [`ApiErrorKind::Unknown`].
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ValidationFailed => "validation_failed",
            Self::Unauthenticated => "unauthenticated",
            Self::Forbidden => "forbidden",
            Self::MissingAbility => "missing_ability",
            Self::TeamBlocked => "team_blocked",
            Self::ResourceNotFound => "resource_not_found",
            Self::MethodNotAllowed => "method_not_allowed",
            Self::Conflict => "conflict",
            Self::RequestRejected => "request_rejected",
            Self::RateLimited => "rate_limited",
            Self::StorageQuotaExceeded => "storage_quota_exceeded",
            Self::FeatureNotOnPlan => "feature_not_on_plan",
            Self::ProviderBudgetExhausted => "provider_budget_exhausted",
            Self::AllowanceExceeded => "allowance_exceeded",
            Self::OverageBudgetExceeded => "overage_budget_exceeded",
            Self::OverageLimitReached => "overage_limit_reached",
            Self::IdempotencyKeyReused => "idempotency_key_reused",
            Self::IdempotencyConflictInFlight => "idempotency_conflict_in_flight",
            Self::LiveCapacityUnavailable => "live_capacity_unavailable",
            Self::LiveAllowanceExhausted => "live_allowance_exhausted",
            Self::LiveConcurrencyLimitReached => "live_concurrency_limit_reached",
            Self::LiveBridgeDispatchFailed => "live_bridge_dispatch_failed",
            Self::LiveStreamStateConflict => "live_stream_state_conflict",
            Self::LiveEventNotLive => "live_event_not_live",
            Self::EventFileWrongType => "event_file_wrong_type",
            Self::EventFileTooLarge => "event_file_too_large",
            Self::EventFileLimitReached => "event_file_limit_reached",
            Self::EventFileInfected => "event_file_infected",
            Self::EventFileCheckUnavailable => "event_file_check_unavailable",
            Self::UploadSizeUnverified => "upload_size_unverified",
            Self::ServiceUnavailable => "service_unavailable",
            Self::ServerError => "server_error",
            Self::Unknown => "unknown",
        }
    }
}

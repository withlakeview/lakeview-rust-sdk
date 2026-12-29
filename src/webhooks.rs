//! Checking that a webhook delivery came from Lakeview.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac};
use sha2::Sha256;

/// The header that carries a signature over a delivery's body alone.
pub const SIGNATURE_HEADER: &str = "Signature";

/// The header that carries the time a delivery was sent and a signature over that
/// time and the body. Its value is `t=<seconds>,v1=<hex>`.
pub const TIMESTAMPED_SIGNATURE_HEADER: &str = "Lakeview-Signature";

/// How [`verify`] judges a delivery. `Check::default()` allows the delivery's time
/// to be 5 minutes from the clock and refuses a delivery without the
/// `Lakeview-Signature` header.
#[derive(Debug, Clone)]
pub struct Check {
    tolerance: Duration,
    require_timestamp: bool,
    now: Option<SystemTime>,
}

impl Default for Check {
    fn default() -> Self {
        Self { tolerance: Duration::from_secs(300), require_timestamp: true, now: None }
    }
}

impl Check {
    /// How far the delivery's time may be from the clock, earlier or later.
    pub fn tolerance(mut self, tolerance: Duration) -> Self {
        self.tolerance = tolerance;
        self
    }

    /// Refuse a delivery that has no `Lakeview-Signature` header. This is the default.
    pub fn require_timestamp(mut self) -> Self {
        self.require_timestamp = true;
        self
    }

    /// Accept a delivery without `Lakeview-Signature` on its `Signature` alone,
    /// as in [`verify_signature`]. A captured delivery can pass at any time.
    /// Use this only until you fix a proxy that drops `Lakeview-Signature`
    /// or test fixtures signed with `Signature` alone.
    #[deprecated(
        note = "Use only until all deliveries include `Lakeview-Signature`. This option will be removed in a later release."
    )]
    pub fn allow_missing_timestamp(mut self) -> Self {
        self.require_timestamp = false;
        self
    }

    /// The clock to judge by, in place of the system clock. For tests.
    pub fn at(mut self, now: SystemTime) -> Self {
        self.now = Some(now);
        self
    }
}

/// Whether a webhook delivery is signed with one of your secrets, by its
/// `Signature` header alone.
///
/// `body` is the request body exactly as it arrived, before any JSON parsing, and
/// `signature` the value of its `Signature` header. Pass every secret that is valid
/// now: while you rotate, that is the new one and the old one. An empty secret is
/// ignored, so an unset one never accepts a delivery.
///
/// This check knows nothing of time, so it gives no protection against a replay: a
/// captured delivery passes it for ever. Use [`verify`], which also reads the
/// `Lakeview-Signature` header.
///
/// ```
/// let body = br#"{"event":"operation.succeeded","data":{}}"#;
/// let signature = "not the right signature";
/// assert!(!lakeview::webhooks::verify_signature(&["whsec_current"], body, Some(signature)));
/// ```
pub fn verify_signature<S: AsRef<[u8]>>(secrets: &[S], body: &[u8], signature: Option<&str>) -> bool {
    let Some(signature) = signature else { return false };
    matches_under_a_secret(secrets, &[body], &[signature])
}

/// Whether a webhook delivery came from Lakeview and is fresh.
///
/// `body` is the request body exactly as it arrived, `signature` the value of its
/// `Signature` header and `timestamped_signature` the value of its
/// `Lakeview-Signature` header; `None` means the request has no such header.
///
/// A delivery with a `Lakeview-Signature` header (`t=<seconds>,v1=<hex>`) is judged
/// by it alone. The hex must be the HMAC-SHA256, under one of your secrets, of the
/// time, a dot and the body, and the time at most the tolerance from the clock. A
/// good `Signature` never makes up for a bad one.
///
/// By default, [`verify`] refuses a delivery without `Lakeview-Signature`.
/// With [`Check::allow_missing_timestamp`], it checks that delivery's `Signature`
/// alone, as in [`verify_signature`].
///
/// A captured delivery still passes inside the tolerance, so make your handler
/// ignore an event id it has already handled.
///
/// ```
/// use lakeview::webhooks::{verify, Check};
///
/// let body = br#"{"event":"operation.succeeded","data":{}}"#;
/// let stale = "t=1,v1=00";
/// assert!(!verify(&["whsec_current"], body, None, Some(stale), &Check::default()));
/// ```
pub fn verify<S: AsRef<[u8]>>(
    secrets: &[S],
    body: &[u8],
    signature: Option<&str>,
    timestamped_signature: Option<&str>,
    check: &Check,
) -> bool {
    let Some(timestamped) = timestamped_signature else {
        return !check.require_timestamp && verify_signature(secrets, body, signature);
    };

    let mut times = Vec::new();
    let mut candidates = Vec::new();
    for part in timestamped.split(',') {
        let (name, value) = part.split_once('=').unwrap_or((part, ""));
        match name {
            "t" => times.push(value),
            "v1" => candidates.push(value),
            _ => {}
        }
    }
    let [time] = times[..] else { return false };
    if time.is_empty() || time.len() > 15 || !time.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    let Ok(sent) = time.parse::<u64>() else { return false };

    let now = check.now.unwrap_or_else(SystemTime::now);
    // A clock set before 1970 reads as 1970, which refuses every real delivery.
    let now = now.duration_since(UNIX_EPOCH).map(|since| since.as_secs()).unwrap_or(0);
    if now.abs_diff(sent) > check.tolerance.as_secs() {
        return false;
    }

    matches_under_a_secret(secrets, &[time.as_bytes(), b".", body], &candidates)
}

/// Whether one of `candidates` is the lower-case hex HMAC-SHA256 of the `signed`
/// parts, joined, under one of the secrets.
fn matches_under_a_secret<S: AsRef<[u8]>>(secrets: &[S], signed: &[&[u8]], candidates: &[&str]) -> bool {
    let mut valid = false;
    for secret in secrets.iter().map(AsRef::as_ref).filter(|secret| !secret.is_empty()) {
        let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret) else {
            continue;
        };
        for part in signed {
            mac.update(part);
        }
        let expected: String = mac.finalize().into_bytes().iter().map(|byte| format!("{byte:02x}")).collect();
        // Every secret and candidate is checked, and each comparison reads every byte, so the
        // time taken says nothing about which one or how much of the signature matched.
        for candidate in candidates {
            valid |= same(expected.as_bytes(), candidate.as_bytes());
        }
    }
    valid
}

fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

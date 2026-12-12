//! Checking that a webhook delivery came from Lakeview.

use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Whether a webhook delivery is signed with one of your secrets.
///
/// `body` is the request body exactly as it arrived, before any JSON parsing, and
/// `signature` the value of its `Signature` header. Pass every secret that is valid
/// now: while you rotate, that is the new one and the old one. An empty secret is
/// ignored, so an unset one never accepts a delivery.
///
/// ```
/// let body = br#"{"event":"operation.succeeded","data":{}}"#;
/// let signature = "not the right signature";
/// assert!(!lakeview::webhooks::verify_signature(&["whsec_current"], body, Some(signature)));
/// ```
pub fn verify_signature<S: AsRef<[u8]>>(secrets: &[S], body: &[u8], signature: Option<&str>) -> bool {
    let Some(signature) = signature else { return false };
    let mut valid = false;
    for secret in secrets.iter().map(AsRef::as_ref).filter(|secret| !secret.is_empty()) {
        let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret) else {
            continue;
        };
        mac.update(body);
        let expected: String = mac.finalize().into_bytes().iter().map(|byte| format!("{byte:02x}")).collect();
        // Every secret is checked, and each comparison reads every byte, so the time
        // taken says nothing about which secret or how much of the signature matched.
        valid |= same(expected.as_bytes(), signature.as_bytes());
    }
    valid
}

fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

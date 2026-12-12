//! Trace ids: the `X-Trace-Id` that names a request in the logs.

use std::time::{SystemTime, UNIX_EPOCH};

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// A fresh ULID: 48 bits of the time in milliseconds, then 80 random bits, as 26
/// characters of Crockford base 32. Lakeview keeps a trace id only when it is one.
pub(crate) fn ulid() -> String {
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis());
    let mut random = [0u8; 10];
    // A trace id is a label, not a secret: without randomness the time still tells requests apart.
    let _ = getrandom::fill(&mut random);
    let mut value: u128 = (millis & 0xFFFF_FFFF_FFFF) << 80;
    value |= random.iter().fold(0u128, |all, byte| (all << 8) | u128::from(*byte));
    (0..26).rev().map(|place| CROCKFORD[((value >> (place * 5)) & 31) as usize] as char).collect()
}

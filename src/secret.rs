//! Values that must not end up in logs.

use crate::wire::{self, Doc, FromWire, ToWire, WireError};
use serde_json::Value;
use std::fmt;

/// A credential: an API token, a stream key, a webhook signing secret.
///
/// `Debug` prints `Secret(..)` and there is no `Display`, so a secret cannot reach a
/// log by accident. Call [`Secret::expose`] where the value itself is needed.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// Wraps a value.
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// The value itself.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(..)")
    }
}

impl From<String> for Secret {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for Secret {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl FromWire for Secret {
    fn empty() -> Result<Self, WireError> {
        Ok(Self(String::new()))
    }

    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        String::from_wire(v, doc).map(Self)
    }
}

impl ToWire for Secret {
    fn to_wire(&self) -> Value {
        Value::String(self.0.clone())
    }
}

/// A presigned storage URL. Its query string is the credential, so `Debug` and
/// `Display` print the URL without it. Call [`PresignedUrl::expose`] for the whole URL.
#[derive(Clone, PartialEq, Eq)]
pub struct PresignedUrl(String);

impl PresignedUrl {
    /// Wraps a URL.
    pub fn new(url: impl Into<String>) -> Self {
        Self(url.into())
    }

    /// The whole URL, query string included.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// The URL up to its query string.
    pub fn without_query(&self) -> &str {
        without_query(&self.0)
    }
}

/// The part of a URL that is safe to print.
pub(crate) fn without_query(url: &str) -> &str {
    url.split(['?', '#']).next().unwrap_or_default()
}

impl fmt::Debug for PresignedUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PresignedUrl({}?..)", self.without_query())
    }
}

impl fmt::Display for PresignedUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.without_query())
    }
}

impl FromWire for PresignedUrl {
    fn empty() -> Result<Self, WireError> {
        Ok(Self(String::new()))
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        wire::text(v).map(|url| Self(url.to_owned()))
    }
}

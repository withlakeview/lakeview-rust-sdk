#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs, missing_debug_implementations)]

mod client;
mod error;
mod exports;
mod extras;
mod generated {
    pub(crate) mod models;
    pub(crate) mod params;
    pub(crate) mod resources;
}
mod http;
mod list;
mod operations;
mod secret;
mod trace;
mod uploads;
pub mod webhooks;
mod wire;

// The tests need the spec and the conformance cases, which are in the repository and
// not in the published crate. The repository's `.cargo/config.toml` sets `repo_tests`,
// so `cargo test` on the published crate runs the README's examples and nothing is missing.
#[cfg(all(test, repo_tests))]
mod tests;

// The agent skill shows the same calls to coding agents, so its examples run as doc
// tests too. The skill is in the repository and not in the published crate, so the
// item exists only where `.cargo/config.toml` sets `repo_tests` for rustdoc.
#[cfg(all(doctest, repo_tests))]
#[doc = include_str!("../skills/lakeview-rust-sdk/SKILL.md")]
pub struct SkillExamples;

pub use client::{Client, ClientBuilder, DEFAULT_BASE_URL};
pub use error::{ApiError, ApiErrorEntry, ApiErrorKind, Error, ErrorCategory};
pub use exports::{ExportDownload, ExportObject, ExportOutcome, ExportProgress};
pub use list::{ListStream, Page};
pub use operations::{TrackedOperation, DEFAULT_MAX_POLLS};
pub use secret::{PresignedUrl, Secret};
pub use uploads::{Upload, UploadProgress, UploadResult};

/// The resources the API returns.
pub mod models {
    pub use crate::generated::models::*;
}

/// The request bodies and filters the calls take.
///
/// Each starts from the fields the API requires, as the arguments of `new`, and has
/// one method for each of the others. A field you do not set is left out of the
/// request. A method that takes an `Option` sends null for `None`, which clears the
/// field.
pub mod params {
    pub use crate::generated::params::*;
}

/// The groups of calls, each reached from a [`Client`] method of the same name.
pub mod resources {
    pub use crate::generated::resources::*;
}

/// What a progress callback asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    /// Go on.
    Continue,
    /// Stop after the part or file just finished. An upload can be resumed.
    Pause,
}

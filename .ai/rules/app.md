---
paths:
    - 'src/**'
---

# Source

These rules are for the hand-written code. `src/generated/` follows them by changing `scripts/generate.py`, never by editing its output.

## One rule, one place

A wire rule, a mapping or a default is written once, and every other site calls it. An error code's `ApiErrorKind` comes from the generator, which reads the codes from `api.json`; a backoff or a clamp is one constant.

## Code earns its place

Every type, function and parameter has a reader and owns behaviour its caller couldn't write in a line. Inline a wrapper that only passes through and a helper that serves one call site.

## Delete what nothing reads

A constant, parameter, function or type that no caller reads is deleted, not kept for later. `#[allow(dead_code)]` is not a way to keep it.

## Read what the server sent

When the server sends a fact, the model reads that field instead of working it out again. A field the spec always sends is not an `Option`. If the server leaves it out, it reads as the type's empty value; the call does not fail.

## Every line reads once

A reader understands each line on one read. Name intent instead of arithmetic tricks. Prefer a `match` on the value or plain `if` statements over a chain of combinators that needs a second read.

## Siblings do it one way

Resources for different endpoints do the same job the same way: a call builds an `ApiRequest`, sends it through `Client::send` and decodes the answer through `FromWire`. A call that takes optional settings is a builder that is awaited, as `Upload` is.

## Handle the states that can happen

Checks and fallbacks exist only for a state the server or the caller can produce: a missing optional field, a hostile retry hint, an expired presigned URL. No `unwrap()` or `expect()` on anything the server or the caller controls; return an `Error`.

## Secrets stay wrapped

A credential is a `Secret` and a presigned URL a `PresignedUrl`, from the wire to the caller. An error message or a `Debug` impl never holds the token or a URL's query string.

## The public API is a contract

Every public item is used by callers outside this repo. Removing, renaming or narrowing one is a breaking change: it needs `feat!`, never `refactor:`. Public enums and structs the API can grow are `#[non_exhaustive]`. Every public item has a doc comment; the build warns without one and the gate fails on the warning.

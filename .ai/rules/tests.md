---
paths:
    - 'src/tests/**'
---

# Tests

## Test our rules, not reqwest's

A test covers behaviour the SDK owns: the path and body a call sends, how a model reads the wire, which `ApiErrorKind` an error code maps to, how polling and retries pace themselves. reqwest's own sending, tokio's timers and the compiler's type checks get no test.

## No network, no real waiting

Tests run over the test transport and the test sleeper that `Client::over` takes. They never open a connection to Lakeview and never sleep for real; a wait is asserted as the duration the sleeper was asked for.

## Conformance cases come from the hub

Every case under `conformance/cases/` runs. None is skipped without a line in the hand-back to the coordinator. A case that looks wrong is reported, not edited: the files are copies.

## One behaviour, one test

Before adding a test, grep for one that already covers the behaviour, a conformance case included. Tests that differ only in their arrangement become one test over a table of inputs.

## A test must be able to fail

Arrange nothing the code under test is meant to do. Break the line the test is about and the test goes red.

## Assert the thing the test is about

Assert the record the test is about: its id, the field the code read, the body the request sent. A length (`assert_eq!(rows.len(), 1)`) passes when the wrong row comes back, so it is never the only assertion. A test that compares a constant with its own literal proves nothing; compare it with the spec.

## Two of each row in a list

A test of a list fakes at least two rows that differ, and asserts each one's id in order. One row cannot show a reader that returns the first row twice or drops the rest.

## The spec proves the generated code

A test fails when an operation or a field of `openapi/v1.json` has no call or model field. Fixtures are checked against the spec the same way, not trusted.

## Delete what nothing calls

A test helper or fixture no test calls is deleted with the test that used it.

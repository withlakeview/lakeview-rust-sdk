# lakeview (Rust SDK)

The Rust SDK for Lakeview's `/api/v1`: the crate `lakeview`, async on reqwest with rustls, for the tokio runtime. `README.md` is the user guide and also the crate's front page on docs.rs: `src/lib.rs` includes it, so every `rust` block in it is compiled by `cargo test --doc`.

## Layout

- `src/generated/` is written by `python3 scripts/generate.py` from `api.json`, the API spec as the hub repo read it. The script only chooses the Rust: what the spec means is decided in the hub. It keeps no list of names, and it stops when two things it prints would get one name. The error kinds are written there too, from the spec's codes. Never edit it by hand: change the script or its inputs and run it again. `python3 scripts/generate.py --check` fails when the files on disk differ from what the script writes.
- The rest of `src/` is written by hand, and it is only this: connecting and the token, sending with retries, the one error type, paging through a list, the upload of a file in parts, the webhook signature check, and the two types that hide a secret. A call that only saves the caller a loop or a second call is not added: callers get statuses and URLs and loop themselves.
- `src/tests/` holds the tests, among them the runner for the conformance cases. They are compiled only with the `repo_tests` setting that `.cargo/config.toml` passes to the compiler, because the published crate has neither the tests nor the files they read. A `RUSTFLAGS` in the environment replaces that setting; the gate fails when none of these tests ran.
- `api.json`, `openapi/v1.json`, `names.json`, `conformance/`, `scripts/signoff-after-push.sh`, `scripts/within.sh` and `scripts/check-hub.sh` are copies from the hub repo, `lakeview-sdks`. They arrive with `../lakeview-sdks/sync.sh <this checkout>`. Never edit the copies. A case, a name or a reading of the spec you think is wrong is reported to the coordinator and fixed in the hub. The generator reads only `api.json`; the tests read `openapi/v1.json` and `names.json` to see that the SDK covers every operation.

## Checks

- `bash scripts/gate.sh` runs everything and stops at the first failure: the hub copies match the hub's main on GitHub (skipped with a note when `../lakeview-sdks` is not there), the generated code is in step, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo doc` with warnings denied, `cargo test` on stable, `cargo +1.85 test` for the declared minimum Rust version, `cargo package`, a check that the package holds only `src/` without `src/tests/`, `README.md`, `CHANGELOG.md`, `LICENSE` and the Cargo files, and `cargo test` on the package unpacked outside the repo.
- `lefthook install` installs the hooks: a conventional subject and no `Co-Authored-By` on commit; before a push `cargo fmt --check` and `scripts/check-hub.sh`.
- GitHub runs the gate on each pull request that is ready for review (`.github/workflows/ci.yml`). `main` requires it to pass.

## Rules

- Coding standards: `.ai/rules/app.md` (`src/**` except `src/tests/**`), `.ai/rules/tests.md` (`src/tests/**`), `.ai/rules/comments.md` (`src/**`, `scripts/**`).
- Every public item is used by outside callers. Removing, renaming or narrowing one is `feat!`, and so is raising `rust-version`.
- Each dependency in `Cargo.toml` has a comment that says why it is there. Add one only with a reason that fits in that comment.
- `Cargo.lock` is committed. The package does not need it, but the gate does: with it, the test on Rust 1.85 uses the same dependency versions on every machine. `.cargo/config.toml` makes `cargo update` and `cargo add` prefer versions that build on the declared `rust-version`; after either, run the gate, and if the Rust 1.85 step names a dependency that needs a newer compiler, pin it with `cargo update <name> --precise <version>`.
- The rules every Lakeview SDK shares are in `conformance/README.md`, under "One rule in every SDK": a dry run is the call's name and `_dry_run`, a field is a credential only by `api.json`'s mark, an error's category is the answer's own, an upload takes its content type from the caller and has no pause, and nothing is added beside the core.
- The API token never appears in an error, in `Debug` output or in a log, and a request to a presigned URL never carries it. Credentials are `Secret` or `PresignedUrl`.
- No real hostname, token or private detail goes into any file. The repo is meant to be public.
- Commits are conventional commits, without `Co-Authored-By`.
- Add a line to `CHANGELOG.md` under the next version for every change a user of the crate can see.
- Never tag, publish or run `scripts/release.sh --publish` without the coordinator. A version published to crates.io can never be deleted.
- Never cite a document by section number. Say the rule in plain words, or quote it.

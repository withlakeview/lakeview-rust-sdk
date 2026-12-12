#!/usr/bin/env bash
#
# The whole gate. Every check runs here, on this machine, not on GitHub. It
# stops at the first step that fails. lefthook runs it before every push, and
# scripts/release.sh runs it before a release.
#
#   hub        openapi/v1.json, names.json and conformance/ equal the hub's
#              copies. Skipped with a note when the hub checkout
#              (lakeview-sdks) is not beside this one.
#   generated  src/generated/ is what scripts/generate.py writes
#   workflows  no GitHub Actions workflow exists
#   fmt, clippy, doc, test
#   msrv       the tests pass on the Rust version Cargo.toml declares
#   package    the crate packages and builds from the package alone, and the
#              package holds only the files a user of the crate needs
set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\ngate: %s\n' "$*"; }

# Found through the shared git dir, so the hub beside the main checkout is
# found from a worktree of this repo as well.
beside="$(dirname "$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")")"
hub="$beside/lakeview-sdks"
if [ -x "$hub/sync.sh" ]; then
  step "hub copies are in step"
  "$hub/sync.sh" --check "$PWD"
else
  step "SKIPPED the hub check: no checkout at $hub. The spec, names and cases were not compared with the hub."
fi

step "generated code is in step"
python3 scripts/generate.py --check

step "no GitHub Actions"
bash scripts/check-workflows.sh

step "cargo fmt --check"
cargo fmt --check

step "cargo clippy"
cargo clippy --all-targets -- -D warnings

step "cargo doc"
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

step "cargo test (stable)"
cargo test

# The minimum Rust version is read from Cargo.toml, so the two cannot drift.
msrv="$(sed -n 's/^rust-version = "\(.*\)"$/\1/p' Cargo.toml)"
[ -n "$msrv" ] || { echo "gate: Cargo.toml has no rust-version." >&2; exit 1; }
if ! rustup toolchain list | grep -q "^$msrv-"; then
  step "installing Rust $msrv"
  rustup toolchain install "$msrv" --profile minimal
fi
# --locked: this run must use the committed Cargo.lock. A fresh resolve could
# pick a dependency version that needs a newer Rust, and the result would
# differ from machine to machine.
step "cargo +$msrv test --locked (minimum Rust version)"
cargo "+$msrv" test --locked

# cargo package refuses uncommitted changes. Before a push the tree is clean
# (the signoff step requires it). Run by hand on a dirty tree, the gate still
# packages, and says so.
dirty=()
if [ -n "$(git status --porcelain)" ]; then
  dirty=(--allow-dirty)
  step "the tree has uncommitted changes; packaging with --allow-dirty"
fi

step "cargo package"
cargo package ${dirty[@]+"${dirty[@]}"}

step "package holds only what a user needs"
files="$(cargo package --list ${dirty[@]+"${dirty[@]}"})"
unwanted="$(grep -vE '^(src/.*\.rs|README\.md|CHANGELOG\.md|LICENSE|Cargo\.toml|Cargo\.toml\.orig|Cargo\.lock|\.cargo_vcs_info\.json)$' <<<"$files" || true)"
tests="$(grep -E '^src/tests(/|\.rs$)' <<<"$files" || true)"
if [ -n "$unwanted$tests" ]; then
  echo "gate: the package holds files it must not:" >&2
  printf '%s\n' $unwanted $tests >&2
  exit 1
fi
for needed in src/lib.rs README.md CHANGELOG.md LICENSE Cargo.toml; do
  grep -qxF "$needed" <<<"$files" || { echo "gate: the package is missing $needed." >&2; exit 1; }
done
echo "gate: $(wc -l <<<"$files" | tr -d ' ') files in the package."

printf '\ngate: all checks passed.\n'

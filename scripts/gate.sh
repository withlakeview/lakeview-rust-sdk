#!/usr/bin/env bash
#
# The whole gate. Every check runs here, on this machine, not on GitHub. It
# stops at the first step that fails. lefthook runs it before every push, and
# scripts/release.sh runs it before a release.
#
#   hub        api.json, openapi/v1.json, names.json, conformance/ and the two
#              shared scripts equal the hub's copies. Skipped with a note when
#              the hub checkout (lakeview-sdks) is not beside this one.
#   generated  src/generated/ is what scripts/generate.py writes
#   workflows  no GitHub Actions workflow exists
#   fmt, clippy, doc, test
#   tests ran  the crate's own tests were compiled in, not only the doc tests
#   msrv       the tests pass on the Rust version Cargo.toml declares
#   package    the crate packages and builds from the package alone, the
#              package holds only the files a user of the crate needs, and
#              `cargo test` passes on the package unpacked outside this repo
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
  step "SKIPPED the hub check: no checkout at $hub. Nothing copied from the hub was compared with it."
fi

step "generated code is in step"
python3 scripts/generate.py --check

step "the generator hides a field marked secret"
python3 scripts/test_generate.py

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

# The crate's own tests are compiled only with the `repo_tests` setting from
# .cargo/config.toml. A RUSTFLAGS in the environment replaces that setting, and
# cargo test would then pass with the doc tests alone.
step "the crate's own tests ran"
own_tests="$(cargo test --lib -- --list 2>/dev/null | grep -c ': test$' || true)"
[ "$own_tests" -gt 0 ] || { echo "gate: none of the crate's own tests ran. Is RUSTFLAGS set? It replaces .cargo/config.toml's repo_tests." >&2; exit 1; }
echo "gate: $own_tests tests of the crate's own."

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

# What someone who repackages the crate runs. The package is unpacked outside this
# repo, where .cargo/config.toml does not reach it, as on their machine.
step "cargo test on the unpacked package"
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)"
unpacked="$(mktemp -d)"
trap 'rm -rf "$unpacked"' EXIT
tar -xzf "target/package/lakeview-$version.crate" -C "$unpacked"
(cd "$unpacked/lakeview-$version" && CARGO_TARGET_DIR="$OLDPWD/target/unpacked" cargo test --locked)

printf '\ngate: all checks passed.\n'

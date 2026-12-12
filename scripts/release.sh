#!/usr/bin/env bash
#
# Release the crate from this machine. For the coordinator only.
#
#   scripts/release.sh            check everything, publish nothing, and print
#                                 the commands a release would run
#   scripts/release.sh --publish  the same checks, then tag and publish
#
# A version published to crates.io can never be deleted or replaced, only
# yanked. So every check comes first, and publishing needs the flag.
#
# Checks, in order:
#   1. the tree is clean and HEAD is origin/main
#   2. CHANGELOG.md's newest entry is the version in Cargo.toml, with a date
#   3. no tag for that version exists, here or on origin
#   4. scripts/gate.sh passes
#   5. cargo publish --dry-run passes
#
# Before running it: set the version in Cargo.toml, give the CHANGELOG entry
# its date in place of "unreleased", commit, and push to main.
set -euo pipefail
cd "$(dirname "$0")/.."
die() { echo "release: $*" >&2; exit 1; }

publish=false
case "${1:-}" in
  "") ;;
  --publish) publish=true ;;
  *) die "unknown argument $1. Usage: scripts/release.sh [--publish]" ;;
esac

git fetch -q origin main || die "cannot fetch origin main."
[ -z "$(git status --porcelain)" ] || die "the tree is dirty; release from a clean checkout of main."
[ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || die "HEAD is not origin/main; check out origin/main first."

version="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)"
[ -n "$version" ] || die "Cargo.toml has no version."
tag="v$version"

entry="$(grep -m1 -E '^## \[' CHANGELOG.md || true)"
case "$entry" in
  "## [$version] - "[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]) ;;
  "## [$version] - "*) die "CHANGELOG.md's entry for $version has no date yet ($entry). Write the release date, commit and push." ;;
  *) die "CHANGELOG.md's newest entry is '$entry', but Cargo.toml says $version." ;;
esac

[ -z "$(git tag -l "$tag")" ] || die "the tag $tag exists already."
[ -z "$(git ls-remote --tags origin "refs/tags/$tag")" ] || die "the tag $tag exists on origin already."

bash scripts/gate.sh
cargo publish --dry-run

echo
echo "release: $version is ready. The release is these commands:"
echo "  git tag -a $tag -m \"$tag\""
echo "  cargo publish"
echo "  git push origin $tag"

if [ "$publish" != true ]; then
  echo "release: nothing was tagged or published. Run scripts/release.sh --publish to do it."
  exit 0
fi

# The tag is pushed only after crates.io took the version, so a failed publish
# leaves nothing on GitHub to take back. Pushing the tag runs the pre-push gate
# once more; the signoff step signs nothing for it, because HEAD already is.
git tag -a "$tag" -m "$tag"
if ! cargo publish; then
  git tag -d "$tag" >/dev/null
  die "cargo publish failed; the local tag $tag was removed and nothing was pushed."
fi
git push origin "$tag"
echo "release: published lakeview $version and pushed $tag."

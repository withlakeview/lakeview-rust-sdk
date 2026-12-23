#!/usr/bin/env bash
#
# Compares the files copied from the SDKs' shared hub with the hub checkout beside this
# repo. Without a checkout there it says so and passes. Run on a push and by gate.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

# Found through the shared git dir, so it works from a worktree of this repo as well.
beside="$(dirname "$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")")"
hub="$beside/lakeview-sdks"
if [ -x "$hub/sync.sh" ]; then
  echo "check-hub: comparing with $hub"
  "$hub/sync.sh" --check "$PWD"
else
  echo "check-hub: SKIPPED, no checkout at $hub. Nothing copied from the hub was compared with it."
fi

#!/usr/bin/env bash
#
# GitHub Actions are not used: every check runs in scripts/gate.sh before a
# push, and a release is a local script. Fails when a file exists under
# .github/workflows, in the working tree or in HEAD, so a workflow cannot come
# back unnoticed.
set -euo pipefail
cd "$(dirname "$0")/.."

# `|| true`: no such folder, or no commit yet, means nothing was found.
found="$( { find .github/workflows -type f 2>/dev/null || true; git ls-tree -r --name-only HEAD -- .github/workflows 2>/dev/null || true; } | sort -u)"
if [ -n "$found" ]; then
  echo "check-workflows: checks belong in scripts/gate.sh, not GitHub Actions. Remove:" >&2
  printf '  %s\n' $found >&2
  exit 1
fi
echo "check-workflows: no GitHub Actions workflow."

#!/usr/bin/env bash

set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "Usage: ./scripts/run-git-flow-release.sh <version>" >&2
  echo "Example: ./scripts/run-git-flow-release.sh 1.2.0" >&2
  exit 2
fi

repository_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repository_root"

version="$1"

if [[ -n "$(git status --porcelain)" ]]; then
  echo "error: the working tree must be clean before starting a release" >&2
  exit 1
fi

cargo set-version "$version" \
  --workspace \
  --dry-run >/dev/null

git flow release start "$version"

# Update version
python3 ./scripts/update-version.py "$version"

git add .
git commit -m "build: bump version to $version"
git flow release finish "$version" --message "Release $version"

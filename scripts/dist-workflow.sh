#!/usr/bin/env bash
# Regenerate with the pinned dist, applying the dispatch guards that 0.32
# cannot express in TOML. Check the result on PRs and before publication.
set -euo pipefail
cd "$(dirname "$0")/.."
workflow=.github/workflows/release.yml
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

git ls-files -z -- Cargo.toml Cargo.lock crates README.md LICENSE-* |
  tar --null -T - -cf - | tar -xf - -C "$tmp"
sed '/^allow-dirty = /d' dist-workspace.toml > "$tmp/dist-workspace.toml"
(cd "$tmp" && dist generate --mode ci)

# Fail on template drift rather than silently dropping a guard.
git -C "$tmp" apply --no-index < scripts/dist-workflow.patch

case ${1:-} in
  --check) diff -u "$workflow" "$tmp/$workflow" ;;
  "") cp "$tmp/$workflow" "$workflow" ;;
  *) echo "usage: $0 [--check]" >&2; exit 2 ;;
esac

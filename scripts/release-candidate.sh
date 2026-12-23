#!/usr/bin/env bash
# Prepare the tracked files only. The dispatch workflow commits a real bump
# once and checks out that commit afresh for verification and publication.
set -euo pipefail
cd "$(dirname "$0")/.."
fail() { echo "$*" >&2; exit 1; }

[[ -z $(git status --porcelain) ]] || fail "Release requires a clean checkout"
number='(0|[1-9][0-9]*)'
stable="^$number\\.$number\\.$number$"
current=$(cargo metadata --locked --format-version 1 --no-deps |
  jq -er '[.packages[].version] | unique | select(length == 1) | first')
[[ $current =~ $stable ]] || fail "Expected one stable workspace version"

# Only bare Typkit tags participate. In particular neither imported history
# supplies a baseline for the first bump.
latest=
tags=$(git tag --list 'v*' --sort=-version:refname)
while read -r tag; do
  if [[ ${tag#v} =~ $stable ]]; then latest=${tag#v}; break; fi
done <<< "$tags"

bump=${1:?expected version X.Y.Z or patch|minor|major}
version=${2:-}
if [[ $bump == version ]]; then
  [[ $version =~ $stable ]] || fail "Specify a stable X.Y.Z"
else
  [[ -z $version && -n $latest ]] || fail "Use version and an explicit X.Y.Z for the first release"
  IFS=. read -r major minor patch <<< "$latest"
  case $bump in
    patch) version=$major.$minor.$((patch + 1)) ;;
    minor) version=$major.$((minor + 1)).0 ;;
    major) version=$((major + 1)).0.0 ;;
    *) fail "Unknown bump: $bump" ;;
  esac
fi

if [[ -n $latest ]] && ! printf '%s\n' "$latest" "$version" | sort -VCu; then
  fail "Already released through v$latest; retry distribution on the existing tag"
fi
if [[ $version != "$current" ]]; then
  printf '%s\n' "$current" "$version" | sort -VC || fail "Cannot downgrade $current"
  cargo release version --workspace --allow-branch HEAD --execute --no-confirm "$version" >&2
  cargo update --workspace --manifest-path demo/Cargo.toml >&2
fi
# Fuzz has its own ignored lock. Refresh it even for a pre-bumped checkout.
cargo update --workspace --manifest-path fuzz/Cargo.toml >&2
for manifest in demo/Cargo.toml fuzz/Cargo.toml; do
  cargo tree --workspace --manifest-path "$manifest" --locked --depth 0 >/dev/null
done

cargo metadata --locked --format-version 1 --no-deps |
  jq -e --arg version "$version" '
    ([.packages[].name] | sort) == ["diotypst", "typst-embed", "typst-pack",
      "typst-pack-cli", "typst-package-source", "typst-session"] and
    all(.packages[]; .version == $version and .publish == null and
      all(.dependencies[] | select(.path); .req == ("^" + $version)))
  ' >/dev/null || fail "Expected six publishable crates and matching internal requirements"
git diff --exit-code -- . ':!Cargo.toml' ':!Cargo.lock' ':!demo/Cargo.lock' >&2
echo "$version"

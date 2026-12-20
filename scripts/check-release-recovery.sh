#!/usr/bin/env bash
# Offline regression check after `just package`. Model an index and downloads
# that agree with each other, even when an archive no longer matches review.
set -euo pipefail
cd "$(dirname "$0")/.."
registry=$(mktemp -d)
trap 'rm -rf "$registry"' EXIT
metadata=$(cargo metadata --locked --format-version 1 --no-deps)
sha=$(git rev-parse HEAD)
version=$(jq -er '.packages[0].version' <<< "$metadata")
dir=$(jq -er .target_directory <<< "$metadata")/package
while read -r name; do
  cp "$dir/$name-$version.crate" "$registry/"
done < <(jq -r '.packages[].name' <<< "$metadata")

export registry version
curl() {
  local url=$4 out=$6 name=${4##*/}
  case $url in
    https://index.crates.io/*)
      local digest
      digest=$(sha256sum < "$registry/$name-$version.crate" | cut -d' ' -f1)
      jq -cn --arg name "$name" --arg vers "$version" --arg cksum "$digest" \
        '{name:$name, vers:$vers, cksum:$cksum, yanked:false}' > "$out" ;;
    https://static.crates.io/*) cp "$registry/$name" "$out" ;;
    *) return 1 ;;
  esac
}
export -f curl

RELEASE_CHECKSUMS=$(
  cd "$registry"
  sha256sum ./*.crate | jq -Rn --arg sha "$sha" --arg version "$version" '
    {sha:$sha, version:$version, crates: ([
      inputs | split("  ./") | {key: (.[1] | rtrimstr("-" + $version + ".crate")), value: .[0]}
    ] | from_entries)}'
)
export RELEASE_CHECKSUMS
bash scripts/release-crates.sh check "$version"

# Keep the clean VCS record intact. Only the independent checksum catches it.
pack=typst-pack-$version
tar -xzf "$registry/$pack.crate" -C "$registry"
rm "$registry/$pack/docs/library.md"
tar -czf "$registry/$pack.crate" -C "$registry" "$pack"
if bash scripts/release-crates.sh check "$version" > "$registry/log" 2>&1; then
  echo "Accepted a changed typst-pack archive" >&2
  exit 1
fi
grep -F 'differs from verified dry run' "$registry/log"

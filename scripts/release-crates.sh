#!/usr/bin/env bash
# Cargo orders workspace uploads and waits for dependencies in the index.
# Only a complete, verified dry run may establish the expected archive bytes.
set -euo pipefail
cd "$(dirname "$0")/.."
fail() { echo "$*" >&2; exit 1; }
mode=${1:?expected dry-run|publish|check}
version=${2:?expected release version}
sha=$(git rev-parse HEAD)
[[ -z $(git status --porcelain) ]] || fail "Dirty release checkout"
metadata=$(cargo metadata --locked --format-version 1 --no-deps)
names=$(jq -er --arg version "$version" '
  .packages | select(length == 6 and all(.[]; .version == $version and .publish == null))
  | .[].name' <<< "$metadata")

case $mode in
  dry-run) ;;
  publish|check)
    jq -se --arg sha "$sha" --arg version "$version" --arg names "$names" '
      length == 1 and (.[0] |
        .sha == $sha and .version == $version and
        (.crates | keys) == ($names | split("\n") | sort) and
        all(.crates[]; length == 64 and test("^[0-9a-f]{64}$")))
    ' <<< "${RELEASE_CHECKSUMS:?Missing verified dry-run checksums}" >/dev/null ||
      fail "Expected six dry-run SHA-256 checksums for $version at $sha"
    ;;
  *) fail "Unknown release mode: $mode" ;;
esac

check_digest() {
  local expected
  expected=$(jq -er --arg name "$1" '.crates[$name]' <<< "$RELEASE_CHECKSUMS")
  [[ $2 == "$expected" ]] || fail "$1: SHA-256 $2 differs from verified dry run $expected"
}

check_source() {
  tar -xOzf "$2" "$1-$version/.cargo_vcs_info.json" |
    jq -se --arg sha "$sha" --arg path "crates/$1" '
      length == 1 and (.[0] |
        .git.sha1 == $sha and (.git.dirty | not) and .path_in_vcs == $path)
    ' >/dev/null || fail "$1 is not from clean $sha"
}

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
exclude=()
missing=()
while read -r name; do
  # All six names have at least four characters and already exist on crates.io.
  # A failed lookup (including 404) is not evidence that a version is free.
  index="https://index.crates.io/${name:0:2}/${name:2:2}/$name"
  curl -fsS --retry 3 "$index" -o "$tmp/index"
  checksum=$(jq -ser --arg name "$name" --arg version "$version" '
    if length == 0 or any(.[]; .name != $name) then error("invalid index")
    else map(select(.vers == $version)) |
      if length == 0 then "missing"
      elif length == 1 and .[0].yanked == false and (.[0].cksum | test("^[0-9a-f]{64}$"))
        then .[0].cksum
      else error("yanked or ambiguous release") end
    end' "$tmp/index")
  if [[ $checksum == missing ]]; then
    echo "$name $version: missing" >&2
    missing+=("$name")
    continue
  fi

  [[ $mode != dry-run ]] || fail "$name $version already exists; resume with the original dry-run checksums"
  echo "$name $version: checking $checksum against $sha" >&2
  check_digest "$name" "$checksum"
  curl -fsS --retry 3 "https://static.crates.io/crates/$name/$name-$version.crate" -o "$tmp/archive"
  printf '%s  %s\n' "$checksum" "$tmp/archive" | sha256sum --check
  check_source "$name" "$tmp/archive"
  exclude+=(--exclude "$name")
done <<< "$names"

if ((${#missing[@]} == 0)); then
  echo "All six crates verified at $sha"
  exit 0
fi
[[ $mode != check ]] || fail "Not all six crates are visible yet"

flags=(--workspace --locked "${exclude[@]}")
if [[ $mode == publish ]]; then
  [[ $sha == "${RELEASE_SHA:?}" && -n ${CARGO_REGISTRY_TOKEN:?} ]]
  # Rehearse the same selection and flags, including on partial retries.
  flags+=(--no-verify)
fi
cargo publish --dry-run "${flags[@]}" >&2

# Pinned Cargo stages publish archives separately from `cargo package`.
dir=$(jq -er .target_directory <<< "$metadata")/package/tmp-crate
crates='{}'
for name in "${missing[@]}"; do
  archive="$dir/$name-$version.crate"
  check_source "$name" "$archive"
  digest=$(sha256sum < "$archive" | cut -d' ' -f1)
  if [[ $mode == publish ]]; then
    check_digest "$name" "$digest"
  else
    crates=$(jq -c --arg name "$name" --arg digest "$digest" '.[$name] = $digest' <<< "$crates")
  fi
done
if [[ $mode == dry-run ]]; then
  jq -cn --arg sha "$sha" --arg version "$version" --argjson crates "$crates" \
    '{sha: $sha, version: $version, crates: $crates}'
else
  cargo publish "${flags[@]}"
fi

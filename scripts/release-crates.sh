#!/usr/bin/env bash
# Cargo orders workspace uploads and waits for dependencies in the index.
# On a retry exclude only immutable archives from this exact Git checkout.
set -euo pipefail
cd "$(dirname "$0")/.."
mode=${1:?expected dry-run|publish|check}
version=${2:?expected release version}
sha=$(git rev-parse HEAD)
[[ -z $(git status --porcelain) ]] || { echo "Dirty release checkout" >&2; exit 1; }
metadata=$(cargo metadata --locked --format-version 1 --no-deps)
names=$(jq -er --arg version "$version" '
  .packages | select(length == 6 and all(.[]; .version == $version and .publish == null))
  | .[].name' <<< "$metadata")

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
      elif length == 1 and .[0].yanked == false then .[0].cksum
      else error("yanked or ambiguous release") end
    end' "$tmp/index")
  if [[ $checksum == missing ]]; then
    echo "$name $version: missing"
    missing+=("$name")
    continue
  fi

  echo "$name $version: checking $checksum against $sha"
  [[ $checksum =~ ^[0-9a-f]{64}$ ]]
  curl -fsS --retry 3 "https://static.crates.io/crates/$name/$name-$version.crate" -o "$tmp/archive"
  printf '%s  %s\n' "$checksum" "$tmp/archive" | sha256sum --check
  tar -xOzf "$tmp/archive" "$name-$version/.cargo_vcs_info.json" |
    jq -e --arg sha "$sha" --arg path "crates/$name" '
      .git.sha1 == $sha and (.git.dirty | not) and .path_in_vcs == $path
    ' >/dev/null || { echo "$name is not from clean $sha; stop and cut a new version" >&2; exit 1; }
  exclude+=(--exclude "$name")
done <<< "$names"

if ((${#missing[@]} == 0)); then
  echo "All six crates verified at $sha"
  exit 0
fi
case $mode in
  check) echo "Not all six crates are visible yet" >&2; exit 1 ;;
  dry-run) flags=(--dry-run) ;;
  publish)
    # Verification already ran without credentials at this SHA.
    [[ $sha == "${RELEASE_SHA:?}" && -n ${CARGO_REGISTRY_TOKEN:?} ]]
    flags=(--no-verify)
    ;;
  *) exit 2 ;;
esac
cargo publish "${flags[@]}" --workspace --locked "${exclude[@]}"

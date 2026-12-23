#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
case ${1:-} in
  native) target=() ;;
  wasm) target=(--target wasm32-unknown-unknown) ;;
  *) echo "usage: $0 native|wasm" >&2; exit 2 ;;
esac
platform=$1

# Test exact package and package/feature names, not substrings or dev edges.
require() {
  local item
  for item in "$@"; do
    if ! grep -Fxq "$item" <<<"$graph"; then
      echo "missing dependency or feature: $item" >&2
      exit 1
    fi
  done
}

exclude() {
  local item
  for item in "$@"; do
    if grep -Fxq "$item" <<<"$graph"; then
      echo "unexpected dependency or feature: $item" >&2
      exit 1
    fi
  done
}

check() {
  local package=$1 features=${2:-}
  local args=(--locked -p "$package" --no-default-features "${target[@]}")
  if [[ -n $features ]]; then
    args+=(--features "$features")
  fi
  echo "Checking $package (${features:-bare}, $platform)"
  graph=$(cargo tree "${args[@]}" --color never --edges normal,build \
    --prefix none --format '{p}|{f}' | awk -F'|' '{
      split($1, package, " ")
      print package[1]
      n = split($2, features, ",")
      for (i = 1; i <= n; i++) print package[1] "/" features[i]
    }')
  require "$package"
  exclude typst-editor typst-editor-dioxus typst-editor-engine typst-editor-model
  if [[ $features == egress ]]; then
    require ureq env_proxy webpki-roots
  else
    exclude ureq env_proxy webpki-roots reqwest native-tls typst-package-source/download
  fi
  if [[ $package != diotypst ]]; then
    exclude dioxus
  fi

  # A standalone check catches missing features masked by dev-dependencies.
  cargo check "${args[@]}"
  # The other native pack selections have dedicated test-* recipes.
  if [[ $platform == native && ( $package != typst-pack || $features == egress ) ]]; then
    cargo test "${args[@]}"
  fi
}

for feature in archive inspect; do
  check typst-package-source "$feature"
  exclude typst typst-library typst-kit typst-pack web-sys typst-package-source/browser
done
if [[ $platform == wasm ]]; then
  check typst-package-source browser,zip
  require web-sys zip
  exclude typst typst-library typst-kit typst-pack
fi

check typst-pack
exclude typst-pack/fs typst-pack/package-reading opendal
check typst-pack package-reading
exclude typst-pack/fs opendal
check typst-pack opendal
require opendal
exclude typst-pack/package-reading typst-pack/fs
check typst-pack opendal,package-reading
require opendal typst-pack/package-reading
exclude typst-pack/fs
if [[ $platform == native ]]; then
  check typst-pack fs
  exclude typst-pack/package-reading opendal
  check typst-pack egress
  require typst-pack/fs typst-pack/package-reading
fi

check typst-embed
exclude typst-pack typst-pdf typst-render typst-kit/datetime
check typst-embed pack
require typst-pack typst-kit/datetime
exclude typst-package-source/archive typst-package-source/browser

check diotypst pack
require typst-embed/pack typst-pack typst-kit/datetime
exclude dioxus typst-session typst-package-source/archive typst-package-source/browser

for feature in "" driver geometry driver,geometry; do
  check typst-session "$feature"
  require typst-embed/ide typst-embed/svg
  exclude typst-pack typst-pdf typst-render typst-kit/datetime typst-package-source/browser
  if [[ ,$feature, == *,driver,* ]]; then
    require typst-session/driver tokio
  else
    exclude typst-session/driver tokio pollster gloo-timers wasm-bindgen-futures
  fi
  if [[ ,$feature, == *,geometry,* ]]; then
    require typst-session/geometry
  else
    exclude typst-session/geometry
  fi
done

check diotypst
exclude dioxus typst-session typst-pack typst-pdf typst-render typst-kit/datetime

for feature in live live,archive live,pack geometry live,geometry; do
  check diotypst "$feature"
  require diotypst/live dioxus/mounted typst-session/driver
  if [[ ,$feature, == *,geometry,* ]]; then
    require diotypst/geometry typst-session/geometry
  else
    exclude diotypst/geometry typst-session/geometry
  fi
  if [[ $feature == live,archive ]]; then
    require typst-package-source/archive typst-package-source/browser
  else
    exclude typst-package-source/archive typst-package-source/browser
  fi
  if [[ $feature == live,pack ]]; then
    require typst-embed/pack typst-pack typst-kit/datetime
  else
    exclude typst-pack typst-pdf typst-render typst-kit/datetime
  fi
done

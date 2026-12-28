#!/bin/sh
set -eu

version='@VERSION@'
base=${TYPST_PACK_DOWNLOAD_URL:-https://github.com/sagikazarmark/typkit/releases/download/v$version}
dest=${CARGO_HOME:-"$HOME/.cargo"}/bin

platform="$(uname -s)-$(uname -m)"
case "$platform" in
    Darwin-arm64) target=aarch64-apple-darwin ;;
    Linux-x86_64|Linux-aarch64)
        if getconf GNU_LIBC_VERSION 2>/dev/null |
            awk -F '[ .]' '$1 == "glibc" && ($2 > 2 || ($2 == 2 && $3 >= 28)) { ok=1 } END { exit !ok }'
        then
            target=${platform#Linux-}-unknown-linux-gnu
        elif [ "$platform" = Linux-x86_64 ]; then
            target=x86_64-unknown-linux-musl
        else
            echo 'Linux ARM64 requires glibc 2.28 or newer.' >&2
            exit 1
        fi ;;
    *) echo "Unsupported platform: $platform" >&2; exit 1 ;;
esac

archive="typst-pack_${version}_${target}.tar.gz"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
(
    cd "$tmp"
    curl -fsSL --retry 3 "$base/$archive" -o "$archive"
    awk -v file="$archive" '$2 == file' > checksum <<'CHECKSUMS'
@CHECKSUMS@
CHECKSUMS
    if command -v sha256sum >/dev/null; then
        sha256sum -c checksum
    else
        shasum -a 256 -c checksum
    fi
    tar -xzf "$archive" typst-pack
)
mkdir -p "$dest"
install -m 755 "$tmp/typst-pack" "$dest/typst-pack"
echo "Installed typst-pack $version in $dest"

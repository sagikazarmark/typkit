#!/usr/bin/env bash
# Assemble the exact files that the read-only verification job hands to GitHub.
set -euo pipefail
version=${1:?expected release version}
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
root=$(git rev-parse --show-toplevel)
targets=$(cd "$root" && devenv eval outputs.release | jq -er '."outputs.release" | keys[]')
cd "$root/target/distrib"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
while read -r target; do
    case "$target" in
        *-windows-msvc) archive="typst-pack-cli-$target.zip" ;;
        *) archive="typst-pack_${version}_${target}.tar.gz" ;;
    esac
    sha256sum "$archive" | cmp "$archive.sha256" -
    dir="$tmp/$archive"
    mkdir "$dir"
    case "$archive" in
        *.zip)
            binary=typst-pack.exe
            unzip -q "$archive" -d "$dir"
            ;;
        *.tar.gz)
            binary=typst-pack
            tar -xzf "$archive" -C "$dir"
            test -x "$dir/$binary"
            ;;
    esac
    test -s "$dir/$binary"
    diff -u <(printf '%s\n' LICENSE-APACHE LICENSE-MIT README.md "$binary") \
        <(find "$dir" -mindepth 1 -printf '%P\n' | LC_ALL=C sort)
    cmp "$root/LICENSE-APACHE" "$dir/LICENSE-APACHE"
    cmp "$root/LICENSE-MIT" "$dir/LICENSE-MIT"
    cmp "$root/crates/typst-pack-cli/README.md" "$dir/README.md"
done <<< "$targets"

installer=typst-pack-cli-installer.sh
cat typst-pack_*.tar.gz.sha256 > "$tmp/checksums"
sed -e "s/@VERSION@/$version/g" -e "/^@CHECKSUMS@$/r $tmp/checksums" \
    -e '/^@CHECKSUMS@$/d' "$root/scripts/$installer" > "$installer"

# Exercise the same installer and archive that users download.
export CARGO_HOME="$root/target/installed"
TYPST_PACK_DOWNLOAD_URL="file://$PWD" sh "$installer"
engine=$(awk -F '"' '/^version = / {print $2; exit}' "$root/crates/typst-pack/embedded-typst.toml")
test "$("$CARGO_HOME/bin/typst-pack" --version)" = "typst-pack $version (Typst $engine)"

git -C "$root" archive --format=tar.gz --prefix="typkit-$version/" HEAD > source.tar.gz
sha256sum source.tar.gz > source.tar.gz.sha256
sha256sum "$installer" > "$installer.sha256"
cat ./*.sha256 > sha256.sum

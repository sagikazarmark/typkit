set ignore-comments := true

# The typst-assets tag the demo's browser fonts come from.
typst_assets_version := "0.15.1"

# List the recipes.
[private]
default:
    @just --list --unsorted

# Check the workspace and both demo builds. Run test-cli-parity separately on x86_64 Linux.
ci: fmt audit deny clippy doc build test test-features build-wasm check-windows package demo-test demo-build demo-build-fullstack

# Build the workspace.
build:
    cargo build --workspace --all-features --locked

# Check formatting in all three workspaces.
fmt:
    cargo fmt --all --check
    cargo fmt --manifest-path demo/Cargo.toml --all --check
    cargo fmt --manifest-path fuzz/Cargo.toml --all --check

# Lint isolated library configurations and all workspace targets.
clippy:
    cargo clippy -p typst-embed --no-default-features --locked -- --deny warnings
    cargo clippy -p typst-package-source --no-default-features --features inspect --locked -- --deny warnings
    cargo clippy --workspace --all-targets --all-features --locked -- --deny warnings

# Run the complete test suite with every crate feature enabled.
test:
    cargo test --workspace --all-features --locked

# Run the suites whose feature gates the all-features build would hide.
test-features: test-core test-fs test-package-reading test-opendal test-cli test-isolated check-isolated-wasm

# Check native dependency boundaries and test isolated selections beyond the pack suites.
test-isolated:
    bash scripts/check-feature-isolation.sh native

# Check portable dependency boundaries and compile each selection for the browser.
check-isolated-wasm:
    bash scripts/check-feature-isolation.sh wasm

# Run the featureless core suite, including identity compatibility checks.
test-core:
    cargo test --package typst-pack --no-default-features --locked

# Check transport isolation on normal/build edges, before dev-dependency unification.
[private]
check-no-egress features:
    #!/usr/bin/env bash
    set -euo pipefail

    # Every crate a typst-pack build links, dev-dependencies excluded, as one
    # bracketed `name version` entry each, so a name matches a crate rather
    # than part of one.
    graph() {
        cargo tree --locked --package typst-pack --no-default-features --features "$1" \
            --edges normal,build --prefix none --format '[{p}]'
    }
    features={{ quote(features) }}
    without_egress=$(graph "$features")
    with_egress=$(graph egress)

    # Every crate this manifest can activate that speaks HTTP. The egress build
    # links each of them, so checking it too keeps a name that matches nothing
    # from passing as an absent transport.
    for transport in env_proxy ureq webpki-roots; do
        if grep -qF "[$transport v" <<<"$without_egress"; then
            echo "the $features feature links the HTTP transport crate $transport" >&2
            exit 1
        fi
        if ! grep -qF "[$transport v" <<<"$with_egress"; then
            echo "the egress feature no longer links $transport; update this list" >&2
            exit 1
        fi
    done

# Run the filesystem suite without egress.
test-fs: (check-no-egress "fs")
    cargo test --package typst-pack --no-default-features --features fs --locked

# Test transport-free package archive expansion on its own.
test-package-reading: (check-no-egress "package-reading")
    cargo test --package typst-pack --no-default-features --features package-reading --locked

# Run the OpenDAL suites with only their own features, audit the packaged feature graph, and build its docs.
[env("RUSTDOCFLAGS", "--deny warnings")]
test-opendal:
    cargo test --package typst-pack --no-default-features --features opendal --locked
    cargo test --package typst-pack --no-default-features --features opendal,package-reading --locked
    bash scripts/check-opendal-compatibility.sh
    cargo doc --package typst-pack --no-default-features --features opendal --no-deps --locked

# Run the ordinary CLI test suite without internal test-only features.
test-cli:
    cargo test --package typst-pack-cli --test cli --locked

# Gate shared CLI behavior against the exact embedded Typst release (x86_64 Linux only).
test-cli-parity:
    #!/usr/bin/env bash
    set -euo pipefail
    target=$(cargo metadata --locked --no-deps --format-version 1 | jq -er .target_directory)
    bash scripts/install-official-typst.sh crates/typst-pack/embedded-typst.toml "$target/official-typst"
    binary=$(cargo build --release --package typst-pack-cli --bin typst-pack --locked \
        --message-format=json-render-diagnostics | jq -er \
        'select(.reason == "compiler-artifact" and .target.name == "typst-pack" and .executable) | .executable')
    TYPST_PACK_OFFICIAL_TYPST="$target/official-typst/typst" \
    TYPST_PACK_REQUIRE_OFFICIAL_TYPST=1 \
    TYPST_PACK_TEST_BINARY="$binary" \
        cargo test --package typst-pack-cli --all-features --test official_typst_cli --locked

# Keep the featureless core, Pack Creation and fixed Document Time included, building on wasm.
build-wasm:
    cargo build --package typst-pack --no-default-features --target wasm32-unknown-unknown --locked

# Type-check the cfg(windows) code paths without a Windows runner.
check-windows:
    cargo check --package typst-pack --no-default-features --features fs,opendal,package-reading,embedded-fonts --target x86_64-pc-windows-gnu --locked

# Run the platform-dependent suites on the host; run it on Linux, macOS, and Windows.
test-platform:
    # Compile coverage only: the OpenDAL adapter has no platform-specific code.
    cargo check --package typst-pack --no-default-features --features opendal --locked
    cargo check --package typst-pack --no-default-features --features opendal,package-reading --locked
    # The filesystem adapter is where platform behavior lives: symlink and
    # alias refusal, entry kinds, staging, and commit all differ per target.
    cargo test --package typst-pack --no-default-features --features fs,opendal,package-reading,embedded-fonts --locked --test creation_conformance
    cargo test --package typst-pack --features fs,embedded-fonts --locked --lib fs::
    cargo test --package typst-pack --features fs,embedded-fonts --locked --test fs --test pack
    # Writing, paths, and stdout are also platform behavior the CLI exposes.
    cargo test --package typst-pack-cli --locked --test cli --test lifecycle_compatibility

# Build the documentation, denying rustdoc warnings.
[env("RUSTDOCFLAGS", "--deny warnings")]
doc:
    cargo doc --workspace --all-features --no-deps --locked

# Audit both tracked Cargo lockfiles and the demo's npm lockfile.
audit:
    cargo audit --file Cargo.lock
    cargo audit --no-fetch --file demo/Cargo.lock
    npm --prefix demo audit --package-lock-only

# Check advisories, bans, licenses and sources for the workspace and demo.
deny:
    cargo deny --locked check --hide-inclusion-graph
    cargo deny --manifest-path demo/Cargo.toml --config deny.toml --locked check --hide-inclusion-graph

# Verify all publishable crates from their packaged sources.
package:
    cargo package --workspace --locked

# Rehearse the registry publication checks without uploading.
[group("release")]
publish-dry-run:
    cargo publish --dry-run --workspace --locked

# Build Tailwind CSS and daisyUI into demo/build.
[working-directory("demo")]
demo-css:
    npm ci
    npm run build

# Fetch the demo's browser fonts from the pinned typst-assets release.
[working-directory("demo")]
demo-fonts:
    #!/usr/bin/env bash
    set -euo pipefail

    fonts=()
    while IFS= read -r font || [[ -n "$font" ]]; do
        fonts+=("$font")
    done < ../crates/diotypst/src/fonts.txt

    prefix="typst-assets-{{ typst_assets_version }}/files/fonts"

    rm -rf public/fonts
    mkdir -p public/fonts
    curl --fail --silent --show-error --location \
        "https://github.com/typst/typst-assets/archive/refs/tags/v{{ typst_assets_version }}.tar.gz" \
        | tar -xz -C public/fonts --strip-components=3 "${fonts[@]/#/$prefix/}"

[private]
demo-assets: demo-css demo-fonts

# Run the demo's shared and server tests.
[working-directory("demo")]
demo-test: demo-css
    cargo test --locked
    cargo test --locked --features server

# Bundle the web SPA and Cloudflare Worker in demo/dist.
[working-directory("demo")]
demo-build: demo-assets
    rm -rf dist
    dx bundle --locked --release --platform web --fullstack false --debug-symbols false --out-dir dist
    worker-build --release --out-dir dist/worker . --locked --no-default-features --features worker

# Build the native fullstack demo in demo/target/fullstack.
[working-directory("demo")]
demo-build-fullstack: demo-assets
    dx bundle --locked --release --fullstack true --debug-symbols false --out-dir target/fullstack

# Deploy the built demo to production.
[group("deployment")]
[working-directory("demo")]
demo-deploy:
    wrangler deploy

# Upload the built demo as a pull request preview.
[group("deployment")]
[working-directory("demo")]
demo-preview pull_request commit:
    #!/usr/bin/env bash
    set -euo pipefail

    pr={{ quote(pull_request) }}
    commit={{ quote(commit) }}
    tag="${commit:0:7}"
    output="$(mktemp)"
    trap 'rm -f "$output"' EXIT

    WRANGLER_OUTPUT_FILE_PATH="$output" wrangler versions upload \
        --tag "$tag" \
        --message "Preview for PR #$pr ($tag)" \
        --preview-alias "pr-$pr" >&2

    jq --compact-output --exit-status 'select(.type == "version-upload")' "$output"

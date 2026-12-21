# Typkit Dioxus demo

[![GitHub Workflow Status](https://img.shields.io/github/actions/workflow/status/sagikazarmark/typkit/demo.yaml?style=flat-square)](https://github.com/sagikazarmark/typkit/actions/workflows/demo.yaml)

A docs-by-example gallery for
[`diotypst`](../crates/diotypst/README.md). Every page mounts a real
feature next to the **exact source that runs it** (rendered with the compile-time `code!`
macro from [`dioxus-code`](https://crates.io/crates/dioxus-code)), so the snippet you read
is guaranteed to be the code you see running. The whole app deploys as a Cloudflare Worker
serving the static SPA plus the package proxy.

## Structure

- `src/app.rs`: router, Typst provider, and the branded application shell.
- `src/components{.rs,/...}`: shared gallery presentation plus the
  Typst-specific file picker controls.
- `src/pages{.rs,/...}`: route components grouped by navigation section.
- `src/examples{.rs,/...}`: focused examples mounted live and quoted with
  `code!`.
- `src/main.rs`: browser entry point and the native Axum server.
- `src/worker.rs` / `src/lib.rs`: Cloudflare Worker package proxy entry point.
- `src/packages.rs`: package policy shared by the native and Worker backends.

## Build targets

The crate builds for three targets via Cargo features:

| Feature | What it is |
| --- | --- |
| `web` | Wasm SPA client; resolves packages through the same-origin package proxy. |
| `server` | Native server: serves the SPA, the Server Render Route, and the package proxy. |
| `worker` | Cloudflare Worker `cdylib`; static assets plus the package proxy route. |

Cloudflare Workers can't run the native package proxy (its downloader does not compile for
Workers), so the Worker reimplements the one route on the Worker `fetch` API.
`src/packages.rs` keeps the allowlist and path validation in one place. The server-rendered
download page needs the `server` flavor; everything else works in both deployments.

## What it covers

**Basics**: a minimal explicit render, the Typst editor with an opt-in debounced
live-preview Render Policy (including stale artifacts on errors), and System Inputs through
`sys.inputs`. The second example on `/editor` attaches two independently zoomable
viewers to a single live session. Click text for a source offset, toggle the second
viewer, or save the current layout as SVG (a ZIP for multiple pages).

**Typst Projects**: a multi-file project built from explicit Project Files, browser
file/directory import with Root Entrypoint selection and font partitioning into the render
Font Set, and a portable `.typk` Project Pack round trip (build & download a pack with a
vendored Package Bundle, load one back, render offline).

**Packages**: Typst Universe downloads through the policy-gated same-origin package proxy
(with per-package World Preparation progress), a Package Bundle embedded into the binary as
a verbatim `.tar.gz` archive, and allowlist denial reported before any request.

**Downloads**: client-side PDF and Page Image Archive downloads prepared from current or
stale render state; HTML artifacts refuse to download.

**Server**: plain HTML forms posting to the fullstack Server Render Route for server-side
PDF and Page Image Archive downloads.

## Prerequisites

The root devenv shell supplies stable Rust, the `wasm32-unknown-unknown` target,
npm, a wasm-capable LLVM Clang, `just` and Wrangler. It selects the Dioxus
and Worker build tools from `demo/Cargo.lock`. Without devenv, install the equivalent
tools yourself. Apple Clang cannot compile the `code!` highlighter for
`wasm32-unknown-unknown`.

## Run locally

From the repository root, in the devenv shell:

```sh
just demo-fonts  # once, and after Typst upgrades
just demo-css    # compile build/style.css
cd demo
dx serve --fullstack \
  @client --platform web --no-default-features --features web \
  @server --platform server --no-default-features --features server
```

`build/style.css` and `public/fonts/` are generated and git-ignored. `just demo-fonts`
fetches the standard fonts from the pinned `typst-assets` tag; npm compiles Tailwind +
daisyUI. Run both before the first `dx serve`. Rerun `npm run build` after editing RSX
classes, or keep `npm run watch` running in another terminal.

To run only the browser SPA, use `dx serve --platform web --no-default-features --features web`.
The package proxy and server download routes are unavailable in that mode.

## Build and deploy

Run the `just` recipes from the repository root.

```sh
just demo-build            # the Worker bundle: dist/public (the SPA) and dist/worker
just demo-build-fullstack  # release build of the native fullstack app (not deployed)
```

To run the built Worker locally, run `wrangler dev` from `demo/`. To deploy it, with
`CLOUDFLARE_ACCOUNT_ID` and `CLOUDFLARE_API_TOKEN` in the environment:

```sh
just demo-deploy
```

[Demo CI](../.github/workflows/demo.yaml) tests and builds both variants on pull
requests and pushes to `main`. Separate jobs deploy the web app and Worker from
the run's `demo-bundle` artifact, which is available for seven days.

- Pushes to `main` deploy to [typst-demo.dioxus.cc](https://typst-demo.dioxus.cc/).
- Same-repository PRs upload a preview and update a PR comment with the commit URL
  and the stable `pr-<number>` alias. Fork and Dependabot PRs only run checks.

The deploy jobs exchange GitHub OIDC tokens for short-lived Cloudflare credentials.
The Cloudflare STS broker must authorize `sagikazarmark/typkit:ci.deploy` for
the `diotypst-demo` Worker.

## Verify

```sh
cd demo
# Shared allowlist rules.
cargo test --locked
# Support helpers (native).
cargo test --locked --features server
# Wasm SPA client (needs build/style.css, see above).
cargo check --locked --no-default-features --features web --target wasm32-unknown-unknown
# Native fullstack server.
cargo check --locked --no-default-features --features server
# Cloudflare Worker.
cargo check --locked --no-default-features --features worker --target wasm32-unknown-unknown
```

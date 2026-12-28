# Typkit Dioxus demo

[![Deploy](https://img.shields.io/github/actions/workflow/status/sagikazarmark/typkit/deploy.yaml?style=flat-square)](https://github.com/sagikazarmark/typkit/actions/workflows/deploy.yaml)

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
- `worker/src/lib.rs`: Cloudflare Worker package proxy entry point.
- `src/packages.rs`: package policy shared by the native and Worker backends.

## Build targets

The `demo` crate builds for two targets via Cargo features:

| Feature | What it is |
| --- | --- |
| `web` | Wasm SPA client; resolves packages through the same-origin package proxy. |
| `server` | Native server: serves the SPA, the Server Render Route, and the package proxy. |

The separate [`demo-worker`](worker/Cargo.toml) crate in this workspace serves
the SPA and implements the package proxy with the Worker `fetch` API. Both
backends use `src/packages.rs` for the allowlist and `typst-package-source`
for path validation. The server-rendered download page needs the `server`
flavor; everything else works in both deployments.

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
npm, a wasm-capable LLVM Clang, `just` and Playwright's Chromium. It selects
the Dioxus and Worker build tools from `demo/Cargo.lock`. The demo recipes
install `cf`, Wrangler and the frontend tools from `demo/package-lock.json`.

## Run locally

From the repository root, in the devenv shell:

```sh
devenv up demo:serve
```

[The demo module](_devenv.nix) fetches fonts from the pinned `typst-assets`
tag, builds Tailwind CSS and daisyUI, and starts the stylesheet watcher and
fullstack Dioxus server. The server uses the first free port starting at 8080.
`build/style.css` and `public/fonts/` are generated and git-ignored.

With the equivalent tools installed manually, run `just build-assets` in
`demo/`, then `just watch-assets` and `just serve` in separate terminals.

To run only the browser SPA, use `dx serve --platform web --no-default-features --features web`.
The package proxy and server download routes are unavailable in that mode.

## Build and deploy

From the repository root, `just demo` lists the demo recipes. Inside `demo/`,
omit the `demo` prefix.

```sh
just demo test             # shared policy and native server tests
just demo build            # Worker and SPA in demo/.cloudflare/output/v1
just demo build-fullstack  # native server and SPA in demo/target/fullstack
```

The two release builds use [devenv outputs](build.nix). To build just the
deployment trees, run `devenv build outputs.demo.cloudflare` or
`devenv build outputs.demo.fullstack` from the repository root.
`dioxus.nix` bundles the application with CSS built from the npm lock and
fonts from the vendored `typst-assets` crate. `workers.nix` builds the
proxy and assembles `worker/` and `public/`. Wrangler's `just bundle`
stages that tree in `demo/dist` for `cf` to package for production or preview.

For the browser checks, start the demo in the background. Playwright waits for
the Dioxus build to finish, then checks font loading, HTML rendering and a
server PDF download. Failure reports go to `demo/build/playwright`.

```sh
devenv up -d demo:serve
devenv processes wait
devenv shell -- just demo e2e
devenv down
```

To run the Worker locally, use `just prepare-cloudflare` then `npm exec -- cf dev`
in `demo/`. For manual deployment, configure Cloudflare authentication and set
`CLOUDFLARE_ACCOUNT_ID` in the root `.env` (see [`.env.dist`](../.env.dist)).
From `demo/`, deploy the output of `just build` or build a named preview:

```sh
npm exec -- cf deploy --prebuilt
npm exec -- cf previews deploy --preview-name my-preview
```

[CI](../.github/workflows/ci.yaml) runs the native tests, fullstack build and
browser checks. [Deploy](../.github/workflows/deploy.yaml) builds the Worker
and SPA without credentials on every pull request and push to `main`.
The `demo-bundle` artifact contains the Cloudflare build output for that
event (production or preview) and is retained for seven days.

- Pushes to `main` deploy to the `production` environment at
  [typst-demo.dioxus.cc](https://typst-demo.dioxus.cc/).
- Same-repository PRs opened by a person deploy to the `preview` environment.
  The action updates a PR comment with the commit URL and the stable
  `pr-<number>` URL. Fork and bot PRs only run checks and builds.

The deploy jobs exchange GitHub OIDC tokens for short-lived Cloudflare credentials.
The Cloudflare STS broker must authorize `sagikazarmark/typkit:worker.deploy` for
the `diotypst-demo` Worker.

## Verify

```sh
cd demo
# Shared allowlist rules.
cargo test --locked
# Support helpers (native).
cargo test --locked --features server
# Wasm SPA client (run `just build-assets` first).
cargo check --locked --no-default-features --features web --target wasm32-unknown-unknown
# Native fullstack server.
cargo check --locked --no-default-features --features server
# Cloudflare Worker.
cargo check --locked -p demo-worker --target wasm32-unknown-unknown
```

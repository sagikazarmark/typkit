# Typkit Dioxus demo

**Edit Typst in the browser and see how [Typkit](../README.md) updates a Dioxus preview.**

Each example shows the Rust source that runs beside it. Try a document,
change the inputs or download the result without installing Typst.

[Live demo](https://typst-demo.dioxus.cc/) · [Project](../README.md) · [Documentation](../docs/README.md) · [API reference](https://docs.rs/diotypst)

[![A field note in the editor with three bird species in the rendered preview](../docs/images/preview.png)](https://typst-demo.dioxus.cc/editor)

## Try it

1. Open [Editor & live preview](https://typst-demo.dioxus.cc/editor).
2. Edit the heading and select **Render now**. Switch to **Live preview**
   to update the result as you type.
3. Scroll to the shared pages example and edit **Live page source**.
   Both views show the same changes.
4. Select **150%** in just one view. Click a word to see its source byte
   offset or choose **Save SVG** to download the current layout.
5. Select **Source** to see how both viewers share a session.

## Examples

| Example | What to try | Source |
|---|---|---|
| [Minimal render](https://typst-demo.dioxus.cc/minimal) | Compare a short Typst document with its HTML preview. | [Rust](src/examples/minimal.rs) |
| [Editor](https://typst-demo.dioxus.cc/editor) | Introduce an error and see the last good preview remain visible. | [Editor](src/examples/editor.rs) · [Shared views](src/examples/live.rs) |
| [System inputs](https://typst-demo.dioxus.cc/sys-inputs) | Change the data without editing the template. | [Rust](src/examples/sys_inputs.rs) |
| [Import files & fonts](https://typst-demo.dioxus.cc/projects/import) | Choose files and select the root entrypoint. | [Rust](src/examples/import.rs) |
| [Project packs](https://typst-demo.dioxus.cc/projects/pack) | Select **Build & download .typk**, then **Load a .typk** to reopen it. | [Rust](src/examples/pack.rs) |
| [Typst Universe](https://typst-demo.dioxus.cc/packages/universe) | Watch package preparation before rendering. | [Rust](src/examples/universe.rs) |
| [Package policy](https://typst-demo.dioxus.cc/packages/policy) | See an import denied before a network request. | [Rust](src/examples/policy.rs) |
| [Page images](https://typst-demo.dioxus.cc/downloads/pages) | Download one PNG per page in a ZIP file. | [Rust](src/examples/page_images.rs) |

## Run locally

Install [devenv](https://devenv.sh/getting-started/) and run this from the
repository root:

```bash
devenv up demo:serve
```

Open the address printed by the server, normally <http://127.0.0.1:8080/>.
The first launch fetches Typst fonts, builds the stylesheet and compiles
the app. Once the fonts load, the overview shows **Render Typst from Dioxus state**.

For a local Worker instead, run `just prepare-cloudflare` and then
`npm exec -- cf dev` in `demo/` from the development shell.

### Without devenv

Use the [Rust toolchain](../rust-toolchain.toml), npm, Just, a WASM-capable
Clang and the Dioxus CLI matching [Cargo.lock](Cargo.lock). In `demo/`,
run `just build-assets`, then `just watch-assets` and `just serve` in
separate terminals. To serve only the browser app, use
`dx serve --platform web --no-default-features --features web` instead of
`just serve`. This mode has no package proxy or server downloads.

## How it works

The [app](src/app.rs) loads fonts and shares a render environment across
pages. Each page mounts an [example](src/examples/) and uses
[`dioxus-code`](https://crates.io/crates/dioxus-code) to display that
component's source. The [Worker](worker/src/lib.rs) and [native server](src/main.rs)
both enforce the [package allowlist](src/packages.rs) for browser requests.

## Limitations

The hosted Worker serves the browser app and package proxy. For
[server-side downloads](src/examples/server_download.rs), run the native
demo locally, open **Server rendering** and choose **Download PDF from the server**.
The [browser PDF example](https://typst-demo.dioxus.cc/downloads/pdf) works on both.

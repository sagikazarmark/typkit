# Typkit

[![CI](https://img.shields.io/github/actions/workflow/status/sagikazarmark/typkit/ci.yaml?style=flat-square&label=CI)](https://github.com/sagikazarmark/typkit/actions/workflows/ci.yaml)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/sagikazarmark/typkit/badge?style=flat-square)](https://securityscorecards.dev/viewer/?uri=github.com/sagikazarmark/typkit)
[![crates.io](https://img.shields.io/crates/v/typst-embed?style=flat-square)](https://crates.io/crates/typst-embed)
[![docs.rs](https://img.shields.io/docsrs/typst-embed?style=flat-square)](https://docs.rs/typst-embed)
[![Rust version](https://img.shields.io/crates/msrv/typst-embed?style=flat-square)](https://crates.io/crates/typst-embed)

**Rust tools for rendering, editing and sharing [Typst](https://typst.app/) projects.**

Render a PDF in a service, keep a live preview in sync with an editor, or send
someone a single file they can compile offline. The in-memory libraries work
on native targets and WebAssembly.

[Live demo](https://typst-demo.dioxus.cc/) · [Examples](demo/README.md) · [Documentation](docs/README.md) · [API reference](https://docs.rs/typst-embed)

[![Typst editor and live preview showing a field note with a count and a list of birds](docs/images/preview.png)](https://typst-demo.dioxus.cc/editor)

## Features

- 🖨️ **Multiple outputs** — Export PDF, SVG and PNG from one layout, or render semantic HTML.
- ✍️ **Live previews** — Share an incremental session across views and jump from a page to its source.
- 📦 **Portable projects** — Save source files, images, fonts and packages in one `.typk` archive.
- 🔎 **Package inspection** — Check uploaded archives and control which imports an application may resolve.
- 🌐 **Dioxus integration** — Render in the browser or serve downloads from a native application.

## Crates

Add the crate you need directly. Typkit is the workspace name.

| Crate | Description | Version | Documentation |
| --- | --- | --- | --- |
| [`typst-embed`](crates/typst-embed/README.md) | Render PDF, PNG, SVG or HTML with your own files, fonts, inputs and packages | [![crates.io](https://img.shields.io/crates/v/typst-embed?style=flat-square)](https://crates.io/crates/typst-embed) | [![docs.rs](https://img.shields.io/docsrs/typst-embed?style=flat-square)](https://docs.rs/typst-embed) |
| [`typst-session`](crates/typst-session/README.md) | Preview edits incrementally and jump from an SVG page to source | [![crates.io](https://img.shields.io/crates/v/typst-session?style=flat-square)](https://crates.io/crates/typst-session) | [![docs.rs](https://img.shields.io/docsrs/typst-session?style=flat-square)](https://docs.rs/typst-session) |
| [`diotypst`](crates/diotypst/README.md) | Build Dioxus views, downloads and server routes | [![crates.io](https://img.shields.io/crates/v/diotypst?style=flat-square)](https://crates.io/crates/diotypst) | [![docs.rs](https://img.shields.io/docsrs/diotypst?style=flat-square)](https://docs.rs/diotypst) |
| [`typst-package-source`](crates/typst-package-source/README.md) | Inspect package uploads or resolve imports without linking the compiler | [![crates.io](https://img.shields.io/crates/v/typst-package-source?style=flat-square)](https://crates.io/crates/typst-package-source) | [![docs.rs](https://img.shields.io/docsrs/typst-package-source?style=flat-square)](https://docs.rs/typst-package-source) |
| [`typst-pack`](crates/typst-pack/README.md) | Build and verify packs in memory, on disk or in object storage | [![crates.io](https://img.shields.io/crates/v/typst-pack?style=flat-square)](https://crates.io/crates/typst-pack) | [![docs.rs](https://img.shields.io/docsrs/typst-pack?style=flat-square)](https://docs.rs/typst-pack) |
| [`typst-pack-cli`](crates/typst-pack-cli/README.md) | Create, inspect, compile or extract a `.typk` from the terminal | [![crates.io](https://img.shields.io/crates/v/typst-pack-cli?style=flat-square)](https://crates.io/crates/typst-pack-cli) | [CLI guide](docs/guides/cli.md) |

## Quick start

### Render a PDF

In a Rust binary project with Rust 1.92 or newer:

```bash
cargo add typst-embed --features pdf,bundled-fonts
```

Put this in `src/main.rs`:

```rust
use typst_embed::{Project, RenderEnvironment, render_pdf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let project = Project::from_source("= Hello, #sys.inputs.name!");
    let env = RenderEnvironment::builder().input("name", "Ada").build()?;
    let pdf = render_pdf(&project, &env)?;
    std::fs::write("hello.pdf", pdf.bytes())?;
    Ok(())
}
```

Run `cargo run` and open `hello.pdf`. The heading reads “Hello, Ada!”.
The project supplies the entrypoint and files. The environment supplies the
other inputs to rendering.

### Share a project

Install the `typst-pack` executable from [Typkit releases](https://github.com/sagikazarmark/typkit/releases/latest)
or with `cargo install typst-pack-cli --locked`. In an empty directory:

```bash
mkdir project
echo '= Hello from Typst' > project/main.typ
typst-pack create project/main.typ hello.typk --embed-fonts --include-typst-embedded-fonts
typst-pack inspect hello.typk
typst-pack compile hello.typk hello.pdf --offline
typst-pack extract hello.typk -o copy/
```

`create` includes the project tree and discovers dependencies by compiling.
It embeds packages by default. The two font flags include the fonts used,
even those shipped with Typst. Resources left external must match by digest.
Use [`.typkignore`](docs/guides/cli.md#choose-the-project-files) to exclude
files before sharing. Enable [`typst-embed/pack`](crates/typst-embed/README.md#project-packs)
to open the same archive in an application.

## Examples

Run the [PDF and SVG example](crates/typst-embed/examples/compile_once.rs)
from the workspace root to export two files from a single layout:

```bash
cargo run --locked -p typst-embed --features pdf,svg,bundled-fonts --example compile_once -- target/exports
```

Try the [live demo](https://typst-demo.dioxus.cc/) or [run it locally](demo/README.md).
The [editor example](demo/src/examples/live.rs) shows how two views share a
live preview and map clicks back to the source.

## Documentation

| I want to… | Start here |
|---|---|
| Render a document in an app | [Projects and worlds](crates/typst-embed/README.md) |
| Connect an editor to a preview | [Sessions](crates/typst-session/README.md) |
| Share a project offline | [CLI guide](docs/guides/cli.md) or [Rust library guide](crates/typst-pack/docs/library.md) |
| Understand what a pack contains | [Pack format](docs/reference/pack-format.md) |

See the [documentation index](docs/README.md) for all guides.

## Feature flags

Only `diotypst` enables a feature by default. Follow each link for the full list.

| Crate | Common choices |
|---|---|
| [`typst-embed`](crates/typst-embed/README.md#feature-flags) | Choose `pdf`, `svg`, `page-images` or `html`. Use `pack` to import `.typk`. |
| [`typst-session`](crates/typst-session/README.md#feature-flags) | `driver` batches edits; `geometry` maps text selections. |
| [`diotypst`](crates/diotypst/README.md#feature-flags) | `dioxus` is on by default. Add `live` for previews or `server` for Axum routes. |
| [`typst-package-source`](crates/typst-package-source/README.md#feature-flags) | `inspect` reads package metadata; `browser` adds browser fetch. |
| [`typst-pack`](crates/typst-pack/README.md#feature-flags) | Choose `fs` or `opendal` for storage. Only `egress` enables filesystem downloads. |

## Platform support

| Platform | Support | Notes |
|---|---|---|
| Linux, macOS, Windows | Supported | Native filesystem access, CLI and rendering |
| Browser WebAssembly | Supported | Supply files and fonts explicitly. The demo uses a same-origin package proxy. |

## Compatibility

Use **0.11** for all direct Typkit dependencies (Rust 1.92+, Typst 0.15.1).
Cargo treats `0.10` and `0.11` as incompatible, so update the requirements
together. Coming from 0.3 or 0.9? See the [migration notes](docs/guides/upgrade-0.10.md).

## Security considerations

Review the project tree before sharing it: unused files can be included.
Pack digests verify content, not authorship. Bound untrusted uploads before
buffering them and isolate HTML generated from untrusted documents.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

# Typkit

[![GitHub Workflow Status](https://img.shields.io/github/actions/workflow/status/sagikazarmark/typkit/ci.yaml?style=flat-square)](https://github.com/sagikazarmark/typkit/actions/workflows/ci.yaml)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/sagikazarmark/typkit/badge?style=flat-square)](https://securityscorecards.dev/viewer/?uri=github.com/sagikazarmark/typkit)

**Rust tools for rendering, editing and sharing [Typst](https://typst.app/) projects.**

Render a PDF in a service, keep a live preview in sync with an editor, or send
someone a single file they can compile offline. The in-memory libraries work
on native targets and WebAssembly.

## Features

| Crate | What you can do | Version | Documentation |
| --- | --- | --- | --- |
| [`typst-embed`](crates/typst-embed/README.md) | Render PDF, PNG, SVG or HTML with your own files, fonts, inputs and packages | [![crates.io](https://img.shields.io/crates/v/typst-embed?style=flat-square)](https://crates.io/crates/typst-embed) | [![docs.rs](https://img.shields.io/docsrs/typst-embed?style=flat-square)](https://docs.rs/typst-embed) |
| [`typst-session`](crates/typst-session/README.md) | Preview edits incrementally and jump from an SVG page to source | [![crates.io](https://img.shields.io/crates/v/typst-session?style=flat-square)](https://crates.io/crates/typst-session) | [![docs.rs](https://img.shields.io/docsrs/typst-session?style=flat-square)](https://docs.rs/typst-session) |
| [`diotypst`](crates/diotypst/README.md) | Build Dioxus views, downloads and server routes | [![crates.io](https://img.shields.io/crates/v/diotypst?style=flat-square)](https://crates.io/crates/diotypst) | [![docs.rs](https://img.shields.io/docsrs/diotypst?style=flat-square)](https://docs.rs/diotypst) |
| [`typst-package-source`](crates/typst-package-source/README.md) | Inspect package uploads or resolve imports without linking the compiler | [![crates.io](https://img.shields.io/crates/v/typst-package-source?style=flat-square)](https://crates.io/crates/typst-package-source) | [![docs.rs](https://img.shields.io/docsrs/typst-package-source?style=flat-square)](https://docs.rs/typst-package-source) |
| [`typst-pack`](crates/typst-pack/README.md) | Build and verify packs in memory, on disk or in object storage | [![crates.io](https://img.shields.io/crates/v/typst-pack?style=flat-square)](https://crates.io/crates/typst-pack) | [![docs.rs](https://img.shields.io/docsrs/typst-pack?style=flat-square)](https://docs.rs/typst-pack) |
| [`typst-pack-cli`](crates/typst-pack-cli/README.md) | Create, inspect, compile or extract a `.typk` from the terminal | [![crates.io](https://img.shields.io/crates/v/typst-pack-cli?style=flat-square)](https://crates.io/crates/typst-pack-cli) | [CLI guide](docs/guides/cli.md) |

Add the crate you need directly. Typkit is the workspace name. Use **0.11**
for all direct Typkit dependencies (Rust 1.92+, Typst 0.15.1). Cargo treats
`0.10` and `0.11` as incompatible, so update the requirements together.
Coming from 0.3 or 0.9? See the [0.10 migration notes](docs/guides/upgrade-0.10.md).

## Quick Start

### Render a PDF

```toml
[dependencies]
typst-embed = { version = "0.11", features = ["pdf", "bundled-fonts"] }
```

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

The project supplies the entrypoint and files. The environment supplies the
other inputs to rendering. For multiple outputs, [export PDF and SVG from
one layout](crates/typst-embed/examples/compile_once.rs).

### Share a project

Install the `typst-pack` executable from [Typkit releases](https://github.com/sagikazarmark/typkit/releases/latest)
or with `cargo install typst-pack-cli --locked`. In an empty directory:

```sh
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

## See it in action

Try the [live demo](https://typst-demo.dioxus.cc/) or [run it locally](demo/README.md).
The [editor example](demo/src/examples/live.rs) shows how two views share a
live preview and map clicks back to the source.

## Documentation

- [Documentation index](docs/README.md): crate guides, examples and reference material.
- [CLI guide](docs/guides/cli.md) and [Rust library guide](crates/typst-pack/docs/library.md):
  create, compile and extract portable projects.
- [Pack format](docs/reference/pack-format.md): the `.typk` archive, manifest and digests.

## Development

CI runs [just](https://just.systems) recipes in the [devenv](https://devenv.sh)
shell. From a clean checkout:

```sh
devenv shell
export CARGO_BUILD_JOBS=3
just ci
just test-platform
just test-cli-parity  # x86_64 Linux only
```

`just ci` checks the workspace, both demo builds and the browser flows.
Use `devenv up demo:serve` to run the demo. See [Contributing](CONTRIBUTING.md)
for targeted checks and [Releasing Typkit](docs/development/releasing.md) for
the shared crate and CLI release process. Report bugs and suggest features in
[GitHub Issues](https://github.com/sagikazarmark/typkit/issues).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

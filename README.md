# Typkit

[![CI](https://github.com/sagikazarmark/typkit/actions/workflows/ci.yaml/badge.svg)](https://github.com/sagikazarmark/typkit/actions/workflows/ci.yaml)

**Rust tools for rendering, editing and sharing [Typst](https://typst.app/) projects.**
Render a PDF in a service, keep a live preview in sync with an editor, or send
someone a single file they can compile offline. The in-memory libraries work
on native targets and WebAssembly.

## Choose a starting point

| I want to… | Use | API |
| --- | --- | --- |
| Create, inspect, compile or extract a `.typk` from the terminal | [`typst-pack-cli`](crates/typst-pack-cli/README.md) | [CLI guide](docs/guides/cli.md) |
| Build and verify packs in Rust, in memory, on disk or in object storage | [`typst-pack`](crates/typst-pack/README.md) | [docs.rs](https://docs.rs/typst-pack) |
| Render a project with my own files, fonts, inputs and packages | [`typst-embed`](crates/typst-embed/README.md) | [docs.rs](https://docs.rs/typst-embed) |
| Preview edits incrementally and jump from an SVG page to source | [`typst-session`](crates/typst-session/README.md) | [docs.rs](https://docs.rs/typst-session) |
| Build Dioxus views, downloads or server routes | [`diotypst`](crates/diotypst/README.md) | [docs.rs](https://docs.rs/diotypst) |
| Inspect package uploads or resolve imports without linking the compiler | [`typst-package-source`](crates/typst-package-source/README.md) | [docs.rs](https://docs.rs/typst-package-source) |

Add the crate you need directly. Typkit is the workspace name. The six crates
share a release version, starting at **0.10.0** (Rust 1.92+, Typst 0.15.1).
Coming from 0.3 or 0.9? See the [upgrade notes](docs/guides/upgrade-0.10.md).

## Render a PDF

```toml
[dependencies]
typst-embed = { version = "0.10", features = ["pdf", "bundled-fonts"] }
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
one layout](crates/typst-embed/examples/compile_once.rs). For interactive
previews, see the [two-view editor example](demo/src/examples/live.rs) or
[run the Dioxus demo](demo/README.md).

## Share a project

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

## Project resources

[Documentation](docs/README.md) · [Contributing](CONTRIBUTING.md) ·
[Issues](https://github.com/sagikazarmark/typkit/issues) ·
[Release guide](docs/development/releasing.md)

## License

Choose either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).

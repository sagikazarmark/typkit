# typst-pack-cli

[![crates.io](https://img.shields.io/crates/v/typst-pack-cli?style=flat-square)](https://crates.io/crates/typst-pack-cli)
[![Rust version](https://img.shields.io/crates/msrv/typst-pack-cli?style=flat-square)](https://crates.io/crates/typst-pack-cli)

**Bundle a Typst project and its fonts and packages into one `.typk` file that
can compile on another machine.**

Part of [Typkit](https://github.com/sagikazarmark/typkit).

`typst-pack` is the command-line tool for the
[`typst-pack`](https://crates.io/crates/typst-pack) library.

## Quick start

Download a binary from the [latest Typkit release](https://github.com/sagikazarmark/typkit/releases/latest)
or build from source:

```bash
cargo install typst-pack-cli --locked
```

In an empty directory, create a project and compile it offline:

```bash
mkdir project
echo '= Hello from Typst' > project/main.typ
typst-pack create project/main.typ project.typk --embed-fonts --include-typst-embedded-fonts
typst-pack inspect project.typk
typst-pack compile project.typk report.pdf --offline
typst-pack extract project.typk -o copy/
```

Open `report.pdf` and compare `copy/main.typ` with the original. `create`
includes the entire project tree except ignored files and `.typk` paths.
Review the tree before sharing it. Packages are embedded by default; the
two font flags also include the fonts used by the document.

## Documentation

See the [CLI guide](https://github.com/sagikazarmark/typkit/blob/main/docs/guides/cli.md)
for every task, or run `typst-pack <command> --help`.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

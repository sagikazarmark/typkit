# typst-pack CLI

[![crates.io](https://img.shields.io/crates/v/typst-pack-cli?style=flat-square)](https://crates.io/crates/typst-pack-cli)

**Bundle a Typst project and its fonts and packages into one `.typk` file that
can compile on another machine.**

`typst-pack` is the command-line tool for the
[`typst-pack`](https://crates.io/crates/typst-pack) library.

## Install

Download a binary from the [latest Typkit release](https://github.com/sagikazarmark/typkit/releases/latest)
or build from source:

```console
cargo install typst-pack-cli --locked
```

## Quick Start

```console
typst-pack create project/main.typ project.typk
typst-pack inspect project.typk
typst-pack compile project.typk report.pdf
typst-pack extract project.typk -o copy/
```

See the [CLI guide](https://github.com/sagikazarmark/typkit/blob/main/docs/guides/cli.md)
for every task, or run `typst-pack <command> --help`.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/sagikazarmark/typkit/blob/main/LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](https://github.com/sagikazarmark/typkit/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

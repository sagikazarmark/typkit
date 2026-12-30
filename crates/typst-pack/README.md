# typst-pack

[![crates.io](https://img.shields.io/crates/v/typst-pack?style=flat-square)](https://crates.io/crates/typst-pack)
[![docs.rs](https://img.shields.io/docsrs/typst-pack?style=flat-square)](https://docs.rs/typst-pack)
[![Rust version](https://img.shields.io/crates/msrv/typst-pack?style=flat-square)](https://crates.io/crates/typst-pack)

**Bundle a Typst project and its fonts and packages into one file that can
compile on another machine.**

Part of [Typkit](https://github.com/sagikazarmark/typkit).

A pack (`.typk`) contains an entrypoint, the project's source and data files,
and the exact packages and fonts the document uses. Packages and fonts can be
embedded for offline, portable compilation or recorded as requirements for the
compiling machine to supply.

This is unrelated to Typst's bundle output (`typst-bundle`). A pack is portable
**input** for later compilation, not a collection of rendered output files.

Use [`typst-pack-cli`](https://crates.io/crates/typst-pack-cli) to
create and compile packs from the terminal. The Rust library lets you
choose where files, packages and fonts come from.

## Quick start

```bash
cargo add typst-pack --features embedded-fonts
```

In `src/main.rs`, build a pack in memory, encode it and compile it with an input:

```rust
use typst_pack::archive::{self, DecodeLimits};
use typst_pack::compile::{self, Input, Output, OutputFormat, Request};
use typst_pack::Pack;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pack = Pack::builder("main.typ")
        .file("main.typ", b"Hello, #sys.inputs.name!".to_vec())
        .build()?;

    // Store or send the `.typk` bytes anywhere...
    let typk: Vec<u8> = archive::encode(&pack);

    // ...and compile them later.
    let pack = archive::decode(&typk, DecodeLimits::default())?;
    let mut request = Request::new(pack, Output::new(OutputFormat::Pdf));
    request.options.inputs.push(("name".into(), Input::from("Jane")));
    let compiled = compile::compile(&request)?;

    assert!(compiled.artifacts[0].bytes.starts_with(b"%PDF"));
    Ok(())
}
```

Run `cargo run` to verify the result begins with the PDF signature.
`Pack::builder` packs exactly what it is given. To discover the packages and
fonts a document uses, start from one of these:

| Task | Start here |
| --- | --- |
| Pack a project directory from disk | [`fs::Packer`](https://docs.rs/typst-pack/latest/typst_pack/fs/struct.Packer.html) |
| Pack in-memory files, supplying packages and fonts yourself | [`create`](https://docs.rs/typst-pack/latest/typst_pack/create/fn.create.html) |
| Find a pack's external packages and fonts on disk | [`fs::Host::resolve`](https://docs.rs/typst-pack/latest/typst_pack/fs/struct.Host.html#method.resolve) |
| Compile a pack | [`compile`](https://docs.rs/typst-pack/latest/typst_pack/compile/fn.compile.html) |
| Read and write packs through object storage | [OpenDAL guide](https://docs.rs/typst-pack/latest/typst_pack/opendal/) |

The [library guide](https://github.com/sagikazarmark/typkit/blob/main/crates/typst-pack/docs/library.md)
walks through these with examples and lists every crate feature.

## Examples

- [diotypst](https://github.com/sagikazarmark/typkit/tree/main/crates/diotypst): Typst integration for
  [Dioxus](https://dioxuslabs.com) apps, which reads and writes `.typk` packs
  in the browser with this library.
- [Live demo](https://typst-demo.dioxus.cc/): diotypst rendering Typst
  documents in the browser, including portable project packs.

## Documentation

- [API reference](https://docs.rs/typst-pack) on docs.rs
- [Pack format](https://github.com/sagikazarmark/typkit/blob/main/docs/reference/pack-format.md):
  the archive, manifest, digests, and identities
- [Library contract](https://github.com/sagikazarmark/typkit/blob/main/docs/reference/library-contract.md):
  guarantees about identity, environment independence, limits, writes, and errors
- [CLI parity inventory](https://github.com/sagikazarmark/typkit/blob/main/docs/reference/cli-parity.md):
  how the CLI follows and differs from `typst compile`

## Feature flags

| Feature | Default | Description |
|---|:---:|---|
| `diagnostics` | | Display source context with `typst-kit` diagnostics. |
| `egress` | | Download missing packages. Enables `fs` and `package-reading`. |
| `embedded-fonts` | | Supply Typst’s standard fonts to the compiler. |
| `fs` | | Read and write on the native filesystem without network access. |
| `opendal` | | Use caller-supplied OpenDAL storage. Add `package-reading` to create packs. |
| `package-reading` | | Expand registry archives without an HTTP client. |
| `parallel` | | Export independent pages in parallel. |

With defaults disabled or no features selected, the in-memory core works
on native targets and WebAssembly. Supply your own fonts and packages.

## Security considerations

Check which files you include before sharing a project. A pack records
resource digests, not the identity of its author. Set `DecodeLimits` for
untrusted archives and bound the input before reading it into memory.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

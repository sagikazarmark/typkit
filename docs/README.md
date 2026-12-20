# Typkit documentation

Start with the [crate chooser and quick starts](../README.md) or
[upgrade from 0.3 or 0.9](guides/upgrade-0.10.md).

## Embed Typst

- [Package sources](../crates/typst-package-source/README.md): resolve imports,
  inspect uploaded archives and enforce package policy.
- [Projects and worlds](../crates/typst-embed/README.md): compile once,
  export in several formats or [edit a pack](../crates/typst-embed/README.md#editing-a-pack).
- [Incremental sessions](../crates/typst-session/README.md): reuse pages and
  navigate to the exact source behind a preview.
- [Dioxus integration](../crates/diotypst/README.md): reactive rendering,
  downloads, live views and server routes. [Run the gallery](../demo/README.md).

## Pack projects

- [CLI guide](guides/cli.md): create, inspect, compile, and extract packs
  with the `typst-pack` command.
- [Library guide](../crates/typst-pack/docs/library.md): pack and compile from Rust, with or
  without a filesystem.
- [OpenDAL guide](../crates/typst-pack/docs/opendal-integration.md): read and
  write packs through object storage.

## Pack reference

- [API reference](https://docs.rs/typst-pack) on docs.rs.
- [Pack format](reference/pack-format.md): the `.typk` archive, its manifest,
  digests, and identities.
- [Library contract](reference/library-contract.md): what the library
  guarantees about identity, environment independence, limits, writes, and
  errors.
- [CLI parity inventory](reference/cli-parity.md): how the CLI follows and
  differs from `typst compile`.

## Development

- [Contributing](../CONTRIBUTING.md) and [releasing Typkit](development/releasing.md).
- [Embedded Typst upgrade procedure](development/embedded-typst-upgrade.md):
  moving to a new Typst release.
- [Workspace boundaries and releases](adr/0022-typkit-workspace.md).
- Pack decisions: [model and identity](adr/0018-pack-model-identity-and-format.md),
  [discovery](adr/0019-create-packs-by-discovery-compile.md),
  [CLI and adapters](adr/0020-library-cli-and-adapters.md),
  [API conventions and process](adr/0021-api-errors-limits-and-process.md).
- [Domain glossary](../CONTEXT.md): the terms used across the code and docs.
- [Research notes](research/): historical investigations, not current
  guidance.
- [Agent instructions](../AGENTS.md): how coding agents work in this repository.

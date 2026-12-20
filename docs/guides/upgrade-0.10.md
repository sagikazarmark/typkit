# Upgrading to Typkit 0.10

The former `diotypst` 0.3 and `typst-pack` 0.9 workspaces now release
together from [Typkit](https://github.com/sagikazarmark/typkit).
Keep your crate names, Rust imports, features and `typst-pack` commands.
The first shared release is 0.10.0. It still embeds Typst 0.15.1.

## Update Cargo requirements

Use Rust 1.92 or newer. Change **every direct requirement** for these
packages to `0.10`, including workspace, target-specific and dev dependencies:

| From | Packages |
| --- | --- |
| `0.3` | `typst-package-source`, `typst-embed`, `typst-session`, `diotypst` |
| `0.9` | `typst-pack`, `typst-pack-cli` (when installing the executable) |

For example, an app that edits packs and uses a headless preview might have:

```toml
[dependencies]
typst-embed = { version = "0.10", features = ["pack"] }
typst-session = { version = "0.10", features = ["driver"] }
```

Cargo treats these pre-1.0 minor versions as incompatible. `cargo update`
alone cannot cross the boundary, and a `[patch.crates-io]` entry cannot
satisfy an old requirement with 0.10. Remove temporary source overrides;
if tracking Git intentionally, use the Typkit repository and `v0.10.0`.
Run `cargo check` to refresh the lock, review `cargo tree -d` for duplicate
toolkit or upstream Typst types, and run `cargo test --locked`. Check each
target you support. Prefer the crates' re-exports; if depending directly on
upstream Typst crates, pin them to `=0.15.1`.

The `archive` features read individual Typst package archives, while `pack`
on `typst-embed` or `diotypst` enables whole `.typk` projects. `live` on
`diotypst` enables the session driver. As before, `diotypst` defaults to
`dioxus`; use `default-features = false` for a server-only build.

## Update CLI installation and automation

Use `cargo install typst-pack-cli --version 0.10.0 --locked` or the
[Typkit binaries and shell installer](cli.md#install). Change release download
URLs to `sagikazarmark/typkit`; the installer is still
`typst-pack-cli-installer.sh`. Check `typst-pack --version` for
`typst-pack 0.10.0 (Typst 0.15.1)`. The [flags, defaults and intentional
differences from Typst](../reference/cli-parity.md) still apply.

Older binaries and release notes remain with
[typst-pack](https://github.com/sagikazarmark/typst-pack/releases) and
[diotypst](https://github.com/sagikazarmark/diotypst/releases). In Typkit's
Git history their tags are `typst-pack/v…` and `diotypst/v…`.

## Keep your packs; expect a one-time compilation cache miss

- **Archive:** [`.typk` format 2](../reference/pack-format.md) needs no
  conversion. Format 1 remains unsupported. `generator` and `typst-version`
  are informational. Re-encoding can change ZIP bytes. An untouched
  `ProjectPack::from_bytes` → `to_bytes` round trip preserves the original
  bytes; [editing](../../crates/typst-embed/README.md#editing-a-pack)
  uses the current encoder.
- **Pack identity:** `Pack::identity()` stays the same for the same project
  and requirements. Metadata edits do not affect it. External package trees
  and whole font containers still have to match the recorded digests.
- **Compilation identity:** caches keyed by `typst-pack/compilation/v1`
  will miss once. Let them repopulate; do not relabel old entries.
  [The v2 key](../reference/pack-format.md#compilation-identity) uses the
  running `TYPST_VERSION` and a behavior revision (initially `1`) instead of
  the human-readable `VERSION`. The pack, normalized request and external
  fulfillment still count. A toolkit version bump alone no longer invalidates
  the cache. Use an artifact checksum if you need byte equality.

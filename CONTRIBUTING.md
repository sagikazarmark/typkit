# Contributing to Typkit

Use [Typkit issues](https://github.com/sagikazarmark/typkit/issues) for bugs
and proposals. Include the crate or command, version, enabled features,
target, smallest reproducer and expected result. For a CLI bug include
`typst-pack --version`; for a rendering difference include the relevant
fonts, packages, inputs and date. Use a sample project you can share.

## Set up a checkout

Install [devenv](https://devenv.sh/) and run these from the repository root:

```sh
devenv shell
export CARGO_BUILD_JOBS=3
just --list
cargo run --locked -p typst-pack-cli --bin typst-pack -- --help
```

The shell provides stable Rust, WASM and Windows GNU cross tools, OpenSSL,
Just and demo tooling. `devenv eval outputs.release` lists the portable
[CLI release builds](docs/development/releasing.md#cli-distribution). The public workspace uses edition
2024 and supports Rust 1.92+. `demo/` and `fuzz/` are separate unpublished
workspaces. Commit intentional changes to the root and demo Cargo locks and
the demo npm lock; the fuzz lock is local. Use `--locked` for routine builds.
The CLI uses Cargo's native release defaults; `--profile size` is opt-in.

## Make and verify a change

Start with the [glossary](CONTEXT.md) and [architecture](docs/adr/0022-typkit-workspace.md).
Keep dependencies and features on the crate that needs them. Write a focused
test for the observable behavior, including failure cases. Update the crate
README and relevant [guides and contracts](docs/README.md) with the change.
Revise an existing decision in place when it changes.

| Area | Local checks |
| --- | --- |
| Common | `just fmt clippy test doc` (format check, warnings as errors for lint and docs, all-feature tests including doctests) |
| Feature boundaries | `just test-features` includes native and WASM isolation, pack core, filesystem, transport-free package reading, packaged OpenDAL consumers and ordinary CLI tests |
| Pack targets | `just build-wasm check-windows` for cross checks; `just test-platform` on Linux, macOS and Windows |
| CLI behavior | `just test-cli-parity` on x86_64 Linux downloads and verifies the official Typst CLI and compares the release executable |
| Dependencies and packaging | `just audit deny package` checks the tracked locks, policies and all six packaged sources |
| [Demo](demo/README.md) | `just demo::test demo::build demo::build-fullstack` tests and builds the web app, Worker and native server. Run `just demo e2e` against `devenv up demo:serve` for browser coverage. |

Run **`just ci` from a clean checkout** for the combined suite, plus
`just test-platform` and `just test-cli-parity` on their supported hosts.
Allow space for separate root and demo targets. `just package` runs
`cargo package --workspace --locked`; the registry dry run is separate
(`just publish-dry-run`). Local checks never deploy. The [Deploy workflow](demo/README.md#build-and-deploy)
deploys `main` to production and previews eligible pull requests.

An all-feature build can hide missing feature gates. For a change to the pack
adapter, for example, check its normal and build dependencies in isolation:

```sh
cargo tree --locked -p typst-embed --no-default-features --features pack -e normal,build
cargo check --locked -p typst-embed --no-default-features --features pack
cargo test --locked -p typst-embed --no-default-features --features pack
```

See the [isolation matrix](scripts/check-feature-isolation.sh) for other
selections. Keep the featureless pack portable and filesystem reads separate
from downloads. Follow the [engine upgrade procedure](docs/development/embedded-typst-upgrade.md)
when touching Typst pins, CLI parity or compilation semantics.

## Documentation and pull requests

`cargo test --locked --workspace --all-features --doc` exercises the library
examples, including the pack library guide with `fs`. Use `no_run` for
snippets needing files, services or a UI runtime. Each published crate needs
its own README and licenses. Check `cargo package --list --locked -p NAME`
and build the unpacked docs with the features from `[package.metadata.docs.rs]`.
Use absolute links in packaged docs for files outside the crate.

Open a focused pull request against `main`. Link the issue, describe user-visible
changes and list the checks run and any host limitations. Version bumps,
publication and distribution follow the [release guide](docs/development/releasing.md).

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), without
any additional terms or conditions.

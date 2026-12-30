# Working on Typkit

Read [CONTEXT.md](CONTEXT.md) and the [workspace decision](docs/adr/0022-typkit-workspace.md)
before exploring. Follow [domain guidance](docs/agents/domain.md) and the
decisions for the area you change.

## Development

- Use the root `devenv shell`, `CARGO_BUILD_JOBS=3` and `just --list`.
  See [CONTRIBUTING.md](CONTRIBUTING.md) for targeted and full checks.
- Six crates share the root manifest. Keep demo and fuzz as independent
  workspaces. Check feature isolation separately from all-feature builds.
- Keep packaged documentation self-contained. For pack changes, check the
  [format](docs/reference/pack-format.md), [library contract](docs/reference/library-contract.md)
  and [CLI parity inventory](docs/reference/cli-parity.md). Follow the
  [engine procedure](docs/development/embedded-typst-upgrade.md) for pins and cache revisions.
- Evaluate the CLI release matrix with `devenv eval outputs.release.targets`.
  [Publication](docs/development/releasing.md), deployment and preview uploads
  are separate maintainer actions, outside normal checks.
- Name every GitHub Actions step. Separate steps with a blank line except
  between consecutive YAML aliases (e.g. `- *checkout` and `- *devenv`).

## Issues

Use [Typkit issues](https://github.com/sagikazarmark/typkit/issues) and the
[tracker conventions](docs/agents/issue-tracker.md) and
[canonical triage labels](docs/agents/triage-labels.md).

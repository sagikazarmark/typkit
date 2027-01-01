# Releasing Typkit

The [Release workflow](../../.github/workflows/release.yaml) coordinates six
crates and the `typst-pack` CLI at one version, commit and annotated tag.
The [demo](#demo) deploys independently.

## Repository setup

- Protect `main` and `v*` tags. Allow the release bot to push the version
  commit and subsequently tag the verified candidate. Keep historical `typst-pack/v*` and
  `diotypst/v*` tags separate from Typkit releases.
- Restrict the `crates` environment to `main`. Configure Trusted Publishing
  for `typst-pack`, `typst-package-source`, `typst-pack-cli`, `typst-embed`,
  `typst-session` and `diotypst` on crates.io. Use `sagikazarmark/typkit`,
  workflow **`release.yaml`**, environment **`crates`**. Retire the old
  `release-dispatch.yaml` authorization when switching.
- Set `CACHIX_CI_CACHE` for the build cache and `CACHIX_CACHE` for the
  native packages. Scope `CACHIX_AUTH_TOKEN` separately to the `cachix-ci`
  and `cachix` environments. Only trusted builds should push.

## Rehearse locally

Use the [development shell](../../CONTRIBUTING.md) in a clean checkout.
`just ci-lib` includes the registry dry run. Existing versions produce
warnings during rehearsal; choose an unused version for publication.

```bash
just ci-lib
just test-platform
just test-cli-parity  # x86_64 Linux
devenv eval outputs.release.targets
devenv build --cores 3 outputs.release.targets.x86_64-unknown-linux-gnu
```

## Publish and distribute

1. Confirm CI on the reviewed commit. Dispatch **Release** on `main`.
   Select `patch`, `minor` or `major` to increment the latest stable version,
   or choose `version` and supply an exact version without `v`.
2. `cargo-release` updates the shared version and sibling requirements and
   commits any changes. Prepare records the resulting SHA, runs
   `cargo publish --dry-run --workspace --locked`, then pushes the commit
   without a tag.
3. The artifact matrix builds the archives at the recorded SHA. After every
   target succeeds, the workflow creates and verifies an annotated tag there.
   The `crates` job obtains a fresh OIDC token and `cargo-publish` publishes
   missing versions in dependency order. Publication is not atomic.
4. GitHub Release waits for both jobs. It downloads the CLI archives from
   the run and creates the release with generated notes. Check the registry
   pages, library documentation and [CLI downloads](../guides/cli.md#install).
   Cachix pins the native CLI packages after publication.

## Recovery

Use **Re-run failed jobs** in the original run (`gh run rerun RUN_ID --failed`).
Keep the selected version, SHA and successful artifacts. Never repeat a
relative bump or move a release tag.

- If the push result is unclear, check the annotated tag, peeled commit and
  `main` history before retrying.
- If an upload failed, check index visibility and resolve any yanks or
  conflicting versions. The publish action skips existing non-yanked
  versions and succeeds when all six exist.
- If release creation was interrupted, inspect the public release and
  drafts first. Confirm the tag, prerelease flag and assets. Leave a
  matching public release alone; reconcile a conflicting state before
  retrying. Retry a failed cache job independently.

## CLI distribution

The [flake](../../flake.nix) exports `typst-pack` as its default package and
overlay. [Cachix](../../.github/workflows/cachix.yaml) builds the native
package on Apple Silicon macOS and ARM64 and x86-64 Linux. To cache an
existing published tag, dispatch **Cachix** with its `v` prefix.

[CI](../../.github/workflows/ci.yaml) and Release call the same
[Artifacts workflow](../../.github/workflows/artifacts.yaml). The
[devenv targets](../../devenv.nix) use `portable-rust.nix` and
`mkReleaseArtifacts` for macOS, Linux (including x86-64 musl) and x86-64
Windows. Each `.tar.gz` contains the executable, CLI README and both
licenses. The Linux glibc parity job in CI compares the packaged CLI with the pinned
official Typst release. The Windows build uses `xwin --accept-license`
for the [Microsoft SDK and CRT](https://go.microsoft.com/fwlink/?LinkId=2086102);
keep SDK downloads out of shared caches.

## Demo

[Demo / CI](../../.github/workflows/demo-ci.yaml) exercises the demo on
pull requests and `main`. [Demo / Deploy](../../.github/workflows/demo-deploy.yaml)
deploys the Nix-built site and Worker to `demo-preview` as soon as the build
finishes for eligible same-repository pull requests. On `main`, deployment
to `demo-production` waits for all demo checks. Authorize the workflow and environment
names in Cloudflare STS for the `diotypst-demo` Worker and `worker.deploy`.
The shared preview action comments on the pull request.

For a manual deployment, configure Cloudflare authentication and set
`CLOUDFLARE_ACCOUNT_ID` in the root `.env` (see [`.env.dist`](../../.env.dist)).
From `demo/` in the development shell, run `just build` and then
`npm exec -- cf deploy` to deploy the packaged output.

After a successful Release, [Demo / Update](../../.github/workflows/demo-update.yaml)
refreshes `demo/Cargo.lock` on `main`. Permit the bot to push that separate
commit. The fuzz lock remains local.

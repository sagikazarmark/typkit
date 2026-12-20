# Releasing Typkit

One version, one source commit, six crates, one `vX.Y.Z` tag and one GitHub
release. The executable is `typst-pack`. Use **Cut release** for publication;
**Release** distributes the CLI from the tag. A tag push alone does not start
distribution.

## Repository setup

- Use `main` as the default branch. Confirm CI and Demo pass on the reviewed
  revision, including native platform jobs and the official CLI comparison.
  Configure branch and tag rules for the release bot: a real bump needs a
  fast-forward, tagging needs contents write, and dispatching dist needs
  actions write. A pre-bumped release needs no branch write.
- Configure the GitHub environment **`crates`** with the required reviewers.
  Confirm ownership and set a crates.io trusted publisher **on each of**
  `typst-pack`, `typst-package-source`, `typst-pack-cli`, `typst-embed`,
  `typst-session` and `diotypst`: owner `sagikazarmark`, repository `typkit`,
  workflow **`release-dispatch.yaml`**, environment **`crates`**. Only its
  publish job requests the OIDC token. No `typkit` crate is needed.
- Before the first push, freeze legacy releases, confirm the imported tips
  and namespaced tag objects against the original repositories, and review
  workflow triggers. Push only the reviewed history to `main` and the
  reviewed namespaced tags. Verify both parents and tag targets from a
  fresh clone. Check branch protection, Scorecard and Dependabot separately
  from PR checks. Disable legacy dispatches at cutover and keep historical
  downloads available.
- For each new release, check that all six proposed versions are free on
  crates.io.

## Rehearse locally

Use a clean checkout and the [development shell](../../CONTRIBUTING.md).
For the first, already versioned candidate:

```sh
git rev-parse HEAD
just ci
just test-platform test-cli-parity  # x86_64 Linux
bash scripts/dist-workflow.sh --check
dist plan --tag v0.10.0
just publish-dry-run
```

Inspect the six `.crate` archives: normalized registry requirements and
feature flags, clean VCS SHA and paths, READMEs, licenses, guides, fixtures
and engine metadata. Exercise the unpacked libraries with minimal features
and in consumers. Verify the demo builds, editor navigation and export,
and exchange a v2 pack between applications, including a save with missing
resources and rejection of a wrong font. Record the reviewed SHA and locks.

For a future bump, rehearse `bash scripts/release-candidate.sh patch` in a
disposable clone with tags. It edits files. Review and commit the proposed
changes locally there before testing the new version. To release an exact
previously reviewed SHA, prepare the bump on `main` first and select its
explicit version.

## Publish and distribute

1. Dispatch [Cut release](../../.github/workflows/release-dispatch.yaml) once
   on the reviewed `main`. **First release: `bump=version`, `version=0.10.0`**
   (no `v`). Later, supply an explicit stable version or choose `patch`,
   `minor` or `major` with the version field empty. Only bare stable `vX.Y.Z`
   tags count. Imported `typst-pack/v*` and `diotypst/v*` tags never count.
2. Record the run and **Prepare release commit** SHA. A real bump uses
   cargo-release to update the shared version and internal requirements,
   reconciles the nested workspaces and commits only `Cargo.toml`,
   `Cargo.lock` and `demo/Cargo.lock`. The fuzz lock is ignored. A matching
   version reuses the commit. The read-only verification job checks out that
   SHA, checks locks, runs `just test` (including the engine gate), verifies
   generated CI, plans dist and dry-runs publication.
3. Before approving `crates`, compare the candidate and locks to the reviewed
   tree. Recheck any changes. Cargo publishes in dependency order and waits
   for index visibility: pack and package-source are independent, CLI follows
   pack, embed follows both libraries, session follows embed, diotypst last.
   Record each result. Uploads are **not atomic**.
4. After verifying all six registry archives, automation creates or confirms
   the annotated tag at the candidate SHA and dispatches
   [Release](../../.github/workflows/release.yml) on that tag. Before hosting,
   [the packaged CLI gate](../../.github/workflows/verify-embedded-typst.yml)
   verifies the registry sources, Linux archive checksum, executable version
   and differential tests against the pinned official Typst binary.
5. Confirm the tag peels to the recorded SHA. Check all six crates.io pages,
   five library docs.rs builds, GitHub assets and checksums. Test the
   [installer](../guides/cli.md#install), `typst-pack --version` and
   `typst-pack inspect` on an existing v2 pack. Repeat consumer checks with
   registry checksums and no local patches, upgrading the editor before
   Typstform. Keep known-good downstream locks until these checks pass.

Demo deployment is separate. Before enabling it, verify repository-specific
`ci.deploy` permissions, credentials, preview aliases and `typst-demo.dioxus.cc`
routing. At migration, retire obsolete publisher permissions, link the new
repository from the originals and transfer relevant open issues. Archiving
the old repositories requires separate owner confirmation.

## Recovery

- **Before upload:** stop, fix and reverify. If a bump already landed, select
  its explicit version when resuming.
- **Partial upload or index delay:** keep the original run, SHA, logs and
  checksums. From a clean checkout at that SHA,
  `bash scripts/release-crates.sh check X.Y.Z` checks visibility. Wait for
  propagation and **rerun failed jobs in the original Cut release run**.
  Retain its successful candidate job. The script rechecks the index,
  SHA-256 and each archive's clean `.cargo_vcs_info.json` commit and path.
  It excludes matching uploads, skips Cargo if all match and blocks tagging
  while any are missing. Investigate conflicts or yanks; correcting published
  contents requires a new shared version. Never move a public tag.
- **Distribution only:** confirm the tag and all six uploads first. Retry
  `release.yml` at the existing tag, for example
  `gh workflow run release.yml --ref v0.10.0 -f tag=v0.10.0`. Both values must
  match. Do not repeat publication. PRs and the default `dry-run` input do
  not host a release.

## Maintaining dist

[dist-workspace.toml](../../dist-workspace.toml) pins dist 0.32.0 and action
commits. Only `typst-pack-cli` ships: `aarch64-apple-darwin`,
`aarch64-unknown-linux-gnu`, `x86_64-unknown-linux-gnu`,
`x86_64-unknown-linux-musl` and `x86_64-pc-windows-msvc`, checksums and the
`typst-pack-cli-installer.sh` shell installer targeting `CARGO_HOME`.

Change the config or [workflow patch](../../scripts/dist-workflow.patch),
run `bash scripts/dist-workflow.sh`, then `bash scripts/dist-workflow.sh --check`.
Review the generated diff, especially tag validation, read-only build jobs
and host prerequisites. The script compares the entire patched output in
place of dist's stock CI check. Keep Dependabot's generated-file exclusion
aligned with `release.yml`.

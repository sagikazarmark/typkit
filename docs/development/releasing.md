# Releasing Typkit

One version, one source commit, six crates, one `vX.Y.Z` tag and one GitHub
release. The executable is `typst-pack`. Use **Cut release** for publication;
**Release** distributes the CLI from the tag. Typkit's workflows use manual
dispatch. [Historical tags](#one-time-history-import) can run older workflows.

## Repository setup

- Use `main` as the default branch. Confirm CI and Deploy pass on the reviewed
  revision, including native platform jobs and the official CLI comparison.
  Configure branch and tag rules for the release bot: a real bump needs a
  fast-forward, tagging needs contents write, and dispatching Release needs
  actions write. A pre-bumped release needs no branch write.
- Configure the GitHub environment **`crates`** with required reviewers and
  access restricted to `main`. Protect release tags against changes.
  Confirm ownership and set a crates.io trusted publisher **on each of**
  `typst-pack`, `typst-package-source`, `typst-pack-cli`, `typst-embed`,
  `typst-session` and `diotypst`: owner `sagikazarmark`, repository `typkit`,
  workflow **`release-dispatch.yaml`**, environment **`crates`**. Only its
  publish job requests the OIDC token. No `typkit` crate is needed.
- For each new release, check that all six proposed versions are free on
  crates.io.

## One-time history import

GitHub reads workflows at the pushed ref. Nine old pack releases through
`v0.7.0` can match even a `typst-pack/v…` tag and request write access.
Neither namespacing, default read permissions nor pushing a large batch
protects a small retry.

1. Freeze legacy releases. Recheck the destination, both imported tips and
   the original tag objects and peeled commits. Push the reviewed commit
   **alone** with `git push --no-follow-tags origin "$sha:refs/heads/main"`.
   Verify both parents, no tags and completed main checks. Record existing
   runs, releases (including drafts) and the Actions policy.
2. **Disable GitHub Actions for the entire Typkit repository** and confirm
   it is disabled before transferring **any** historical tag. If unavailable,
   defer the tags. Keep it disabled through every retry. Use `--no-follow-tags`
   and explicit same-name refspecs for only the 14 reviewed `refs/tags/typst-pack/v*`
   and `refs/tags/diotypst/v*` refs. Never mirror, push all tags, rewrite
   workflows or recreate tag objects.
3. From a fresh clone verify every ref object and peel against the source
   map, ancestry, and no bare `v*` tags. Check for unexpected queued or
   completed runs and releases/drafts. Stop on discrepancies. Only then
   restore Actions, recheck activity and confirm branch protection, Scorecard
   and Dependabot. Disable legacy dispatches at cutover; retain old downloads.

## Rehearse locally

Use a clean checkout and the [development shell](../../CONTRIBUTING.md).
For the first, already versioned candidate:

```sh
git rev-parse HEAD
just ci
just test-platform test-cli-parity  # x86_64 Linux
devenv eval outputs.release
devenv build --cores 3 outputs.release.x86_64-unknown-linux-gnu
bash scripts/release-crates.sh dry-run 0.10.0 > ../verified-0.10.0.json
```

Inspect the six `.crate` archives: normalized registry requirements and
feature flags, clean VCS SHA and paths, READMEs, licenses, guides, fixtures
and engine metadata. Exercise the unpacked libraries with minimal features
and in consumers. Verify the demo builds, editor navigation and export,
and exchange a v2 pack between applications, including a save with missing
resources and rejection of a wrong font. Keep the SHA, locks and JSON outside
the checkout. After `just package`, `bash scripts/check-release-recovery.sh`
also tests rejection of a modified download with a matching index checksum.
The release dry run uses `cargo publish --dry-run --workspace --locked`
with verification and records all six SHA-256 digests from Cargo's
`target/package/tmp-crate/`. A fresh dry run requires six unused versions.
An existing upload requires the [original verification record](#recovery).

Before irreversible uploads, run **Release** with `tag=dry-run` on the
reviewed `main` SHA. Require five real platform builds, the `release-assets`
artifact and the packaged checks.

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
   SHA, checks locks, runs `just test` (including the engine gate), evaluates
   the Nix release builds and dry-runs publication.
3. Save the JSON from **Verify release commit** with the run ID. Before
   approving `crates`, compare its SHA, version and six digests to the local
   dry run at that exact commit. Recheck the tree and locks, especially after
   a bump. Stop on any difference. The publish job checks existing uploads
   and compares a new dry run of the missing selection to that job output
   before invoking Cargo for real. Cargo publishes in dependency order and waits
   for index visibility: pack and package-source are independent, CLI follows
   pack, embed follows both libraries, session follows embed, diotypst last.
   Record each result. Uploads are **not atomic**.
4. After verifying all six registry archives, automation creates or confirms
   the annotated tag at the candidate SHA with the verified JSON in its
   message body and dispatches
   [Release](../../.github/workflows/release.yml) on that tag. Release
   reads the record from the tag and verifies the registry archives again.
   It checks the CLI archives, runs the installer and compares the installed
   Linux binary against the pinned official Typst binary before hosting.
5. Confirm the tag peels to the recorded SHA. Check all six crates.io pages,
   five library docs.rs builds, GitHub assets and checksums. Test the
   [installer](../guides/cli.md#install), `typst-pack --version` and
   `typst-pack inspect` on an existing v2 pack. Repeat consumer checks with
   registry checksums and no local patches, upgrading the editor before
   Typstform. Keep known-good downstream locks until these checks pass.

The [Deploy workflow](../../demo/README.md#build-and-deploy) runs independently
of crate releases, on pushes to `main` and eligible pull requests.
At migration, retire obsolete publisher permissions, link the new
repository from the originals and transfer relevant open issues. Archiving
the old repositories requires separate owner confirmation.

## Recovery

- **Before upload:** stop, fix and reverify. If a bump already landed, select
  its explicit version when resuming.
- **Partial upload or index delay:** keep the original run, SHA, logs and
  verified JSON. From a clean checkout at that SHA, run:

  ```sh
  RELEASE_CHECKSUMS="$(cat ../verified-0.10.0.json)" \
    bash scripts/release-crates.sh check 0.10.0
  ```

  This fails while any upload is missing. Wait for known successes to
  propagate. Every visible download must match the independent dry run and
  index SHA-256, with clean `.cargo_vcs_info.json` SHA and path. Only then
  **rerun failed jobs in the original Cut release run**, retaining candidate
  and verification outputs. Never repeat a relative bump. Matching uploads
  are excluded; all six matching skips Cargo. Tagging requires all six.
- **Missing evidence, mismatch or yank:** stop. Never rebuild the expected
  list from registry data. Inspect all archive members, normalized manifests,
  included locks and toolchain against the reviewed dry run. Correcting a
  published crate requires a new shared version. Never move a public tag.
- **Distribution only:** verify all six as above, the tag's peeled SHA and
  its JSON body (`git for-each-ref --format='%(body)' refs/tags/v0.10.0`).
  Check pending runs, releases **including drafts** and existing assets with
  maintainer access. `gh release create` is not an upsert. If a release exists,
  compare its state, files and checksums with the verified `release-assets` artifact.
  Leave a complete public release alone. Stop for owner reconciliation of a
  draft or incomplete release; do not blindly delete or replace assets.
  Only if no release or active run exists, retry just
  `gh workflow run release.yml --ref v0.10.0 -f tag=v0.10.0`. Both values
  must match the verified tag. A retry uses the tagged workflow, not fixes
  on `main`. Do not repeat publication.

## CLI distribution

[CI](../../.github/workflows/ci.yaml) and Release call the same read-only
[artifact workflow](../../.github/workflows/release-artifacts.yaml).
Every pull request and push to `main` builds all five CLI archives and runs
the official Typst comparison against the installed Linux CLI. Download the
verified `release-assets` artifact from the run for seven days. Release
rebuilds at the selected ref and publishes only from a verified tag.

[nix/release.nix](../../nix/release.nix) defines the targets and archive
contents. [devenv.yaml](../../devenv.yaml) selects the released builders;
`devenv.lock` pins the inputs, including `devenv-extras`. Each Linux runner
builds one target with `portable-rust.nix`, which checks the resulting
binary's architecture, runtime libraries and ABI. The Windows build uses
`xwin --accept-license` for the [Microsoft SDK and CRT](https://go.microsoft.com/fwlink/?LinkId=2086102).
Keep `xwin-downloads-*` and `xwin-sdk-*` out of shared caches.

`mkReleaseArtifacts` produces flat `.tar.gz` archives for Linux and macOS
and checksums for those and the Windows ZIP. Each contains the CLI, both
licenses and its README. [release-assets.sh](../../scripts/release-assets.sh)
checks those files, embeds the Unix archive hashes in the installer, adds
`source.tar.gz` from the exact commit and writes `sha256.sum`. The only
job with write access downloads the verified files and creates the GitHub
release. `tag=dry-run` skips registry checks and that final job.

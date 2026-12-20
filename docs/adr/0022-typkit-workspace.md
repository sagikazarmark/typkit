# ADR-0022: One Typkit workspace with independent capabilities

## Status

Accepted

## Context

Applications exchange projects between a pack CLI, embedded renderers and
live editors. The Rust APIs also exchange upstream Typst types. Separate
release schedules made it easy to select incompatible types or to test a
local combination that consumers could not resolve. A package proxy still
needs to build without the compiler, and an editor without a particular UI.

## Decision

Publish the existing six crates from one Cargo workspace. Keep their names
and `crates/<name>` paths. There is no facade crate. Production dependencies
point from consumer to provider:

| Consumer | Internal dependencies |
| --- | --- |
| `typst-package-source` | None |
| `typst-pack` | None |
| `typst-pack-cli` | `typst-pack` |
| `typst-embed` | `typst-package-source`; optionally `typst-pack` via `pack` |
| `typst-session` | `typst-embed` with `ide` and `svg` |
| `diotypst` | `typst-embed`, `typst-package-source`; optionally `typst-session` with `driver` via `live` |

**Resource ownership.** Package sources resolve Typst package specs into
bundles under caller policy. Embed composes editable projects, render
environments and worlds, prepares packages and performs one-shot rendering.
Sessions retain the world and tie navigation to the displayed generation.
Dioxus provides views and hooks; applications own editing and render policy.

**Exchange boundary.** Pack owns the validated snapshot, discovery,
requirements, digest checks, `.typk` codec and pack compilation (ADRs
0018–0020). Embed adapts that model through `ProjectPack`; pack never
depends on embed. A package upload and a project pack have different
validation and preservation requirements. Keep their readers separate.
Likewise, live mutable worlds and closed pack compilation have different
resource and time policies. Share the engine without conflating those APIs.

**Dependency policy.** Specify internal dependencies by path and compatible
version with defaults off. Enable capabilities at the consuming edge, in
particular `typst-kit/datetime` at pack. Pin the upstream Typst family
exactly, currently `=0.15.1`. Its types cross public boundaries, so changing
the engine is a coordinated breaking release. Check the packaged engine
declaration, manifests, locks, demo fonts and official CLI together.

**Release identity.** Starting at 0.10.0, use one version, one immutable
commit, one `vX.Y.Z` tag and one GitHub release including the CLI. Keep
both source histories and original tag objects under `typst-pack/v*` and
`diotypst/v*`. Historical GitHub releases stay in the original repositories.
Demo and fuzz are unpublished nested workspaces. The editor and Typstform
are downstream applications with their own release decisions.

## Consequences

- Check isolated normal/build graphs and compile each selection. Workspace
  feature unification can hide a missing edge or pull in a downloader.
  Selecting pack also brings its exporters, even in an embed build.
- Publish in dependency order. A shared version does not make registry
  uploads atomic; [resume at the same commit](../development/releasing.md#recovery).
- The workspace release, upstream engine, archive format and semantic
  identities are separate contracts. A release alone changes neither
  [pack nor compilation identity](0018-pack-model-identity-and-format.md).

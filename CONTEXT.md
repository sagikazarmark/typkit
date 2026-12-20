# Typkit glossary

An application edits a **Typst Project** and supplies a **Render Environment**.
A **Pack** captures a project snapshot and exact resource requirements for
exchange. A **Live Session** retains an incremental world for previews.
See the [workspace decision](docs/adr/0022-typkit-workspace.md) for ownership,
the [pack format](docs/reference/pack-format.md) for encodings and the
[library contract](docs/reference/library-contract.md) for guarantees.

## Projects and exchange

**Typst Project** (`typst_embed::Project`):
One root entrypoint plus explicit files, assets and data addressed by project
paths. A project can be edited before packages or fonts are available.
_Avoid_: Document Bundle, DocumentWorkspace, loose source string, resolved packages

**Root Entrypoint**:
The Project Path that Typst treats as `World::main` for a Typst Project.
_Avoid_: Main file embedded in a loader, ambient current document

**Project File** (`ProjectFile`):
A named byte resource inside a Typst Project, addressed by a Project Path and available for includes, images, fonts, or data loading.
_Avoid_: loose file, external asset, host file

**Project Path** (Typst's `VirtualPath`):
A normalized Typst path inside a Typst Project; rooted and root-relative spellings normalize to the same path, and escaping paths are rejected.
_Avoid_: parent-directory escape, host path

**Project snapshot** (`typst_pack::ProjectSnapshot`):
The entrypoint and complete file set at a point in time, validated for packing.
When reading a directory, membership is structural: all regular files below
the root except `.typk` paths and what the ignore file excludes. Compilation
never selects project files.

**Pack**:
A validated, portable Typst project: one entrypoint, its project files, and the
packages and font containers it requires. A pack is self-contained when every
requirement is embedded.

**Pack archive (`.typk`)**:
The ZIP representation of a pack. Its layout and encoding do not affect the
pack's identity; decoded bytes become a pack only after verification.

**Project Pack** (`typst_embed::ProjectPack`):
The application view of a validated pack. It connects a Typst Project to
embedded resources and exact external requirements. An untouched import can
return the original archive bytes. Replacing the project preserves requirements
without rediscovering them.
_Avoid_: Project bundle, re-packed Universe archive, tar.gz project export

## Packing and compilation

**Pack format and project format**:
A pack format encodes a whole pack losslessly; `.typk` is the only one. A
project format stores only a project's files and entrypoint, as a project
directory does. A project becomes a pack only by creation, and a pack written
in a project format loses its requirements and embedded dependencies.

**Manifest**:
`typst-pack.toml` inside the archive. Declares the format version, entrypoint,
every file with its digest, the packages, and the font containers with their
faces. Readers verify it against the archive's members.

**Metadata**:
A pack's descriptive name, description, and authors. It is not part of the
pack's identity.

**Ignore file (`.typkignore`)**:
Gitignore-style rules at the root of a project directory that exclude files
from the pack; the ignore file itself is a project file. Nested `.typkignore`
files, and any `.typkignore` read from storage, are ordinary project files.

**Package**:
A Typst package identified by its spec (`@namespace/name:version`). A pack
stores its complete file tree (the package tree) or requires it externally.

**Package catalog**:
The package trees a caller supplies to creation, each under its spec.

**Package read failure**:
The recorded reason a package could not be supplied to creation. Creation
reports it at the import that needs the package instead of asking for it again.

**Font container and face**:
A container is one font file or collection, identified by its digest; a face is
one font inside it (family, style, weight, stretch). Requirements are whole
containers: every face of a required container is available at compile time.

**Typst's embedded fonts**:
The fonts shipped inside Typst itself, such as Libertinus Serif and New
Computer Modern. Unrelated to whether a pack embeds a font: a pack records
them as external unless its creator asks to embed them too.
The feature names are `embedded-fonts` in pack and `bundled-fonts` in embed
and diotypst. Neither means the bytes have been stored inside an archive.

**Requirement**:
A package spec or font container a pack needs, with its digest and whether it
is embedded or external.

**Embedded and external**:
An embedded package or font is stored in the pack. An external one is recorded
by digest and supplied by the caller at compile time. The CLI calls an embedded
package *vendored*.

**Fulfillment**:
Supplying the external packages and fonts a pack requires. Only a supplied tree
or container with the required digest is used; anything missing is reported by
package spec or font family.

**Discovery compile**:
The compile that pack creation runs to learn which packages and fonts the
document uses. Its target, inputs, document time, and features do not become
pack state. Creation may stop with the missing package specs, to be resumed
once the caller supplies them.
_Avoid_: representative compile

**Variant**:
An extra set of inputs for discovery. Creation compiles each variant too and
requires the union of what any compile used.

**Pack storage adapter**:
The part of typst-pack that reads projects, packages, and fonts from one kind
of source and writes packs and outputs to it, around a core that does no I/O:
the filesystem packer and the OpenDAL packer.

**Host**:
Where a machine keeps the fonts and packages typst-pack may use: system and
configured font directories, Typst's embedded fonts, the local package
directory, and the package cache. The filesystem packer discovers a project's
dependencies in a host, and compiling a pack takes its external requirements
from one. Fonts are offered from a host without being read; only a font a
document uses is loaded.

**Pack egress**:
Permission for the filesystem adapter to download packages from Typst Universe
during discovery or external fulfillment. The CLI's `--offline` disables
downloads. Core pack compilation itself never has network access.

**Input**:
A `sys.inputs` value supplied per compilation: a string, or bytes read from a
file. Inputs never change a pack's files or requirements.

**Target**:
Typst's document model, paged or HTML. Discovery uses one target; each output
format implies the target it needs.

**Output**:
A compiled artifact. PDF and HTML produce one document; PNG and SVG produce one
artifact per selected page, numbered by its page in the source document.

**Document time**:
The explicit value used for Typst's `datetime.today()`: absent, a fixed date,
or a Unix timestamp read in UTC or at a local UTC offset. The library never
reads the wall clock on its own, so the document time is absent until a caller
sets it; the CLI captures the host's local time when no timestamp is given, as
Typst does.

**Digest, pack identity, compilation identity**:
A digest is SHA-256 written `sha256:<hex>`. The pack identity digests the
entrypoint, project files, and requirements (not metadata or archive layout);
the compilation identity adds the running Typst version, the compilation
behavior revision, the normalized request, and the external dependencies used.

**Extraction**:
Writing a pack's project files, and optionally its embedded packages and fonts,
back into an editable directory tree. Each extracted file is a project file, a
package file, or a font container.

## Embedding and rendering

**File Loader**:
A synchronous lookup seam that returns Project File bytes by Project Path. Typst source files and binary files use the same byte resource; the Root Entrypoint is configured separately from the loader.
_Avoid_: Source Loader, Resource Loader, main-file loader, host filesystem adapter

**World Preparation**:
All work that must finish before Typst rendering can read resources synchronously, such as DB or object-store reads, browser fetch/cache, package download, and font loading.
_Avoid_: Async World lookup, lazy network world, implicit package world

**Render Environment**:
The explicit reusable non-source base used to compose Complete Typst Worlds, including Package Bundles, the Font Set, the render date, and System Inputs. Clones may share immutable package storage and prepared font state; the environment remains a value describing render configuration, not a World.
_Avoid_: Ambient host environment, hidden render state

**Render Date**:
The calendar date an application supplies for `datetime.today()`. The default
is fixed, unlike the CLI's local clock or the pack library's absent document time.

**System Inputs**:
Explicit Typst values installed into the Typst library and visible to document code through `sys.inputs`.
_Avoid_: Environment variables, CLI args, ambient application state

**Complete Typst World**:
A Typst World that can be rendered directly because it supplies its root entrypoint, Typst library features, System Inputs, and the source, file, package, font, and date resources Typst may request.
_Avoid_: Source string plus world, incomplete world

**Project World** (`ProjectWorld`):
The crate-owned Complete Typst World built from a Typst Project, its Render Environment, explicit Typst library features, and prepared resources. Named for the Typst Project it is built from, not for the resource boundary it enforces.
_Avoid_: SandboxedWorld, WorkspaceWorld, generic world, hidden project renderer

**World Overlay**:
A layered Typst World that supplies explicit document resources, exact resource replacements, or selected render-context overrides before delegating unresolved requests to a base Complete Typst World. Overlay precedence is explicit; it is not mutation of the base world.
_Avoid_: Implicit merge, mutable base world, hidden override

**Render Artifact**:
Output produced from a Typst Project, such as a PDF, Page Image, or HTML Artifact.
_Avoid_: Preview blob, output file

**Stale Artifact**:
The latest successful Render Artifact shown while the current Typst Project has not rendered successfully.
_Avoid_: Current preview, hidden failure

**Render Capability**:
An artifact format available for a given target and feature set. The one-shot
render API supports `pdf`, `page-images` and `html`; requesting an absent
capability is an explicit error. Embed also offers typed `svg` export.
_Avoid_: Silent fallback, hidden unsupported format

**Page Image**:
A raster image of one rendered Typst page. Multi-page PNG output is a collection of page images, not one stitched image.
_Avoid_: PNG document, stitched image

**Page Image Options**:
The requested fidelity settings for Page Image output, such as scale or DPI.
_Avoid_: Global PNG resolution, CSS-inferred download quality

**Page Image Archive**:
A downloadable archive containing one Page Image per rendered Typst page.
_Avoid_: Multi-page PNG, repeated browser downloads

**HTML Artifact**:
A self-contained semantic HTML rendering of a Typst Project. It is not expected to be pixel-equivalent to PDF output or Page Images, and user-authored HTML artifacts should be treated as untrusted when embedded.
_Avoid_: HTML page preview, pixel-perfect HTML

## Package preparation

**Package Source**:
An explicit place a Typst Project may use during World Preparation to resolve Typst packages: the `PackageSource` trait plus implementations such as in-memory bundles, embedded archives, package directories, and registry downloads, composable in ordered chains.
_Avoid_: Implicit network fetch, automatic package download

**Package Policy**:
An explicit allowlist/denylist deciding which packages a Package Source may resolve, matching at namespace, name, or exact-version granularity with deny winning over allow.
_Avoid_: Hidden download gate, implicit trust in a registry

**Package Preparation**:
The World Preparation fixed-point loop that preflight-compiles a Typst Project, resolves Observed Package Dependencies through a Package Source, and repeats until nothing is missing, no progress is made, or an iteration cap is reached.
_Avoid_: Unlimited recompiles, mid-compile fetch by default

**Vendored Package Archive**:
A verbatim Typst Universe `.tar.gz` archive downloaded ahead of time for embedding into a binary, serving from disk, or proxying; never re-packed.
_Avoid_: Re-packed archive, unpacked loose files as the exchange format

**Lazy Package Resolution**:
The explicit opt-in exception (feature flag plus builder call) that lets a native Project World resolve packages synchronously mid-render through a synchronous Package Source.
_Avoid_: Default behavior, ambient network during world lookup

**Package Bundle**:
A set of package files identified by an exact Typst package spec. Fulfilling
a pack requirement additionally checks the digest of the package tree.
_Avoid_: Loose package files, latest package alias

**Observed Package Dependency**:
An exact Package Spec that Typst requested during a preflight compile or render. It is evidence from one run, not the canonical package contract for a Typst Project or template.
_Avoid_: Declared package, required package, complete dependency graph

## Application resources

**Project Import**:
A user action that creates a Typst Project from selected files or a selected directory and identifies one Root Entrypoint.
_Avoid_: Single-file upload, raw source paste

**Project Validation**:
Checks that a Typst Project can be rendered as a coherent unit, such as requiring the Root Entrypoint to exist and Project Paths to be unique.
_Avoid_: Silent overwrite, implicit empty root

**Font Set**:
The explicit collection of fonts available while rendering a Typst Project.
_Avoid_: Ambient system fonts, hidden browser fonts

**Diagnostic**:
A Typst warning or error surfaced during rendering, ideally tied to a Typst source identity and source range. Project-built worlds may additionally map that identity to a Project Path.
_Avoid_: Plain error string, silent render failure, project-only location

## Live previews

**Live Session** (`typst_session::Session`):
The UI-independent owner of one incremental Project World. Edits change the
input revision. Compilation updates diagnostics and, on success, the layout
and SVG pages.

**Snapshot and generation**:
A snapshot describes preview state, including the last successful pages,
which can be stale. Each compilation attempt has its own generation. Use
the displayed layout generation to query the exact compiled sources; an
older layout, uncompiled edits or a failed attempt invalidate navigation.
This preview snapshot is distinct from a pack's project snapshot.

**Driver**:
An optional owner of a Live Session that batches edits and publishes state
to subscribers. It can acquire missing packages from a supplied source.

## Dioxus integration

**Render Policy**:
The app decides which signal reaches a Render Session: for example, a value
committed on a button press or a debounced stream of edits.
_Avoid_: Hidden rerendering, debouncing the signal the editor widget displays

**Render Session** (`diotypst::RenderSession`):
The declarative Dioxus flow combining World Preparation and Render State.
It renders synchronously on mount and reacts to project, view and environment
changes, including newly prepared packages. For shared incremental SVG
previews, `diotypst/live` instead exposes views of a Live Session via its Driver.
_Avoid_: Ambient render loop, imperative render triggers, hand-chained preparation and render hooks

**Headless Component**:
A Dioxus component that provides Typst rendering or download behavior without prescribing visual styling or fixed markup.
_Avoid_: Styled widget, demo-only component

**World Render Flow** (`use_world_render`, the `TypstWorld` component):
The low-level rendering state, hook, or component that consumes an owned Complete Typst World and a Render Format. It owns artifact state and reactive rendering only; World Preparation and World composition belong to higher layers.
_Avoid_: Project input parsing, package fetching, hidden World construction

**Typst Provider**:
A Dioxus context provider for shared Typst rendering defaults and services, such as a Render Environment, backend choice, policy defaults, or named presets. It does not own the current document unless explicitly modeled as a document-specific provider.
_Avoid_: Ambient current world, hidden document owner

**Typst Component**:
A high-level Dioxus component that composes and prepares a Complete Typst World for one document input, then delegates rendering to a World Render Flow for a selected view format, using provider defaults when present.
_Avoid_: Headless render state, download action, implicit format switch

**Download Action**:
A user-triggered request to obtain a PDF, Page Image, or Page Image Archive for the current Typst Project, using a current successful render or rendering on demand.
_Avoid_: Styled download button, blind file link, HTML download

**Download Backend**:
The place a Download Action obtains its bytes from, such as client-side rendering or a Server Render Route.
_Avoid_: Separate download API, hidden backend switch

**Server Render Route**:
A Dioxus fullstack route that renders a Typst Project on the server and returns a PDF, Page Image, or Page Image Archive as a downloadable response.
_Avoid_: Standalone CLI demo, unrelated backend framework

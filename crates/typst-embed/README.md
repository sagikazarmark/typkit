# typst-embed

[![crates.io](https://img.shields.io/crates/v/typst-embed?style=flat-square)](https://crates.io/crates/typst-embed)
[![docs.rs](https://img.shields.io/docsrs/typst-embed?style=flat-square)](https://docs.rs/typst-embed)

**Embed Typst in an application: explicit projects, worlds, and rendering across native and wasm targets.**

This crate owns the target-agnostic path from an explicit Typst Project and Render Environment to a complete Typst `World` and its Render Artifacts (PDF, PNG, SVG, semantic HTML), including diagnostics and the package preparation loop. It does not read host files or fetch packages implicitly during Typst world lookup. It extends [typst-kit](https://docs.rs/typst-kit) with the explicit, in-memory, wasm-safe path that closed-world and in-browser rendering need.

## Install

```toml
[dependencies]
typst-embed = "0.11"
```

## Quick Start

```rust
use typst_embed::{Project, RenderEnvironment};

let project = Project::from_source("= Hello");
let environment = RenderEnvironment::builder()
    .input("customer", "Acme")
    .build()
    .expect("render environment should be valid");

let world = environment.world(project)
    .expect("project should be valid");
```

Render Environment clones share immutable package storage and lazily prepared font state.
Use `environment.world_builder(project).html().build()` to enable Typst's HTML feature.

## Incremental editing

Keep one `ProjectWorld` between compilations. File edits, entrypoint changes and
`replace_project` retain the file store and reuse unaffected parsed sources. Cloned
projects share file bytes. `world.project()` and `world.environment()` expose the current
project and base environment.

```rust
use typst_embed::{Project, RenderEnvironment, compile_paged};

let mut world = RenderEnvironment::default().world(Project::from_source("Draft"))?;
compile_paged(&world).expect("valid draft");
world.set_file("chapter.typ", "Hello, #sys.inputs.name!")?;
world.set_main("/chapter.typ")?;
world.remove_file("main.typ")?;
let updated = world.environment().to_builder().input("name", "Ada").build()?;
world.replace_environment(updated);
let compiled = compile_paged(&world).expect("valid chapter");
assert_eq!(compiled.document.pages().len(), 1);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Both `Project` and `ProjectWorld` accept `set_file(path, bytes)` for insertion or replacement,
`remove_file(path)` and `set_main(path)`. Paths normalize like the builder. Invalid paths
and missing entrypoints fail without changing the project. Removing an absent file returns
`Ok(false)`; removing the current root returns `CannotRemoveRoot`. Select another file first.

`replace_environment` replaces inputs, fonts, date and package bundles together, keeping
the world's Typst features. To update a single package, use the environment builder's
`replace_package_bundle`. `replace_package_overrides` sets a separate `PackageBundleSet`
that survives environment changes. Each spec shadows the **whole** environment bundle;
only absent specs can reach an explicitly configured lazy source. Drain
`take_missing_packages()` after each compile for unique unresolved requests since the
previous drain, including cached failures. Missing files inside known bundles don't count.

Resolve diagnostics and IDE queries against the same world before the next change.
With `ide`, `ProjectWorld` implements `typst_ide::IdeWorld` and lists project files for
completion. Use `World::source` for the actual incremental source, not a fresh parse.

## Feature Flags

- `pdf`, `page-images`, `svg`, `html`: independently selectable exports; see below.
- `bundled-fonts`: include Typst's standard fonts; omit it when the application
  supplies an explicit Font Set at runtime.
- `system-fonts` (native): makes `FontSet::with_system_fonts()` available. Discovery
  requires this explicit call; the opt-in does not cross serialization.
- `ide`: implement and re-export `IdeWorld` using the pinned `typst-ide`.
- `serde`: serializable projects, environments, and Package Policies.
- `archive` (wasm-safe): parse verbatim Typst Universe `.tar.gz` archives into Package
  Bundles.
- `fs-packages` (native): serve unpacked packages from Typst CLI-style package
  directories.
- `download` (native): download packages from a Typst Universe-style registry.
- `system-downloader` (native): the built-in native HTTPS downloader from typst-kit.
  Uses the operating system's TLS stack, which links OpenSSL on Linux.
- `rustls-downloader` (native): the same job with rustls, so the build links no OpenSSL
  and no system TLS library, and needs no pkg-config or libssl-dev. Trust roots still
  come from the platform certificate store. rustls's `ring` backend still compiles a
  small amount of C and assembly through `cc`, so a C compiler is still required. Pick
  one downloader or the other; enabling `system-downloader` anywhere in the build brings
  OpenSSL back through Cargo feature unification.
- `pack` (wasm-safe): read and write portable `.typk` Project Pack archives (pack format
  version 2). Reads are bounded by typst-pack's default decode limits
  (512 MiB archive, 100,000 members, 256 MiB per member, 2 GiB expanded content); bound
  untrusted input yourself before reading it.
- `vendor` (native): pre-download verbatim package archives for embedding.
- `lazy-packages`: opt-in synchronous mid-render package resolution. Off by default: it
  lets a native Project World reach a Package Source during Typst world lookup, which
  relaxes the "no implicit I/O mid-render" guarantee the rest of the crate holds.

## Domain Model

- `Project` is the document input: one root Typst entrypoint plus explicit Project Files addressed by normalized root-relative paths.
- `RenderEnvironment` is non-source render context: Package Bundles, fonts, deterministic render date, and Typst `sys.inputs`.
- `ProjectWorld` is the crate-owned complete Typst `World` built from an explicit Typst Project and Render Environment.
- `WorldOverlay` layers exact resource overrides over an existing complete world without mutating the base world.

Font registration order is bundled (if selected), native system (if requested), then
explicit files in insertion order. Append project fonts with `with_font_files` after
application files. `with_fallback_font_files` adds last-resort faces: only gaps in
regular coverage participate in automatic fallback, while explicit selection still
loads the full face. Reapply project fonts when composing a new base environment.

## Render Capabilities

`compile_paged(&world)` works without export features. It returns a `Compilation<PagedDocument>`
with the document and all warnings, or a `Vec<RenderDiagnostic>` containing errors followed by
warnings. The document can be reused for multiple exports:

| Feature | Export from an existing document |
| --- | --- |
| `pdf` | `export_pdf(&world, &document, &PdfOptions::default())` uses automatic identification. Pass custom Typst PDF options as needed. |
| `page-images` | `export_page_images(&document, PageImageOptions::new(1.5))` gives one PNG per page at 108 ppi (pixels per point × 72). |
| `svg` | `export_svg(&document)` gives one `SvgPage` per page with `svg`, `width_pt`, and `height_pt`. Use `export_svg_page(page)` or `export_svg_page_with_options(page, &SvgOptions { render_bleed: true, pretty: false })` for one page. Dimensions include any rendered bleed. |
| `html` | A separate target: build with `environment.world_builder(project).html().build()`, then `compile_html(&world)` and `export_html(&world, &compiled.document)` for pretty semantic HTML. |

For example, enable `pdf,svg,bundled-fonts` to produce a PDF and SVG pages from one layout:

```rust
# #[cfg(all(feature = "pdf", feature = "svg", feature = "bundled-fonts"))]
# {
use typst_embed::{Project, RenderEnvironment, PdfOptions, compile_paged, export_pdf, export_svg};

let world = RenderEnvironment::default().world(Project::from_source("= Hello"))?;
let compiled = compile_paged(&world).expect("valid Typst");
let pdf = export_pdf(&world, &compiled.document, &PdfOptions::default())?;
let pages = export_svg(&compiled.document);
assert!(pdf.bytes().starts_with(b"%PDF-"));
assert!(pages[0].svg.starts_with("<svg"));
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

Run the [example](https://github.com/sagikazarmark/typkit/blob/main/crates/typst-embed/examples/compile_once.rs) from the workspace to write `scaled.pdf` and
`scaled.svg` to `target/exports`, both from the same 100 × 50 pt page:

```sh
cargo run --locked -p typst-embed --features pdf,svg,bundled-fonts --example compile_once -- target/exports
```

Reuse a layout only while the project, inputs, fonts, packages, date, features and target
still match. PDF and HTML export use the original world to locate exporter errors. Rebuilding
it can lose incremental span identities. Export failures report their own diagnostics; keep
`compiled.warnings` alongside them.

The one-shot `render_*` functions still reject unknown fonts. `render_artifact` accepts PDF,
PNG or HTML and returns `RenderError::UnsupportedFormat` for disabled backends. SVG is a
typed export only. For application-specific font policy, use the compilation APIs and check
`RenderDiagnostic::missing_font()` without discarding other messages.

### Diagnostic locations

`to_render_diagnostics(&world, messages)` accepts Typst diagnostics from any `World`, including
export errors. Each message retains its severity, hints and available source identity. Package
files have a separate package spec and path, without a project path. `byte_range()` is an
optional half-open range of UTF-8 bytes within that file. `source_range()` uses zero-based
lines and Unicode scalar columns with an exclusive end. In `é🙂 #oops`, `oops` spans bytes
`8..12` and columns `4..8`; add one only for display (`1:5`).

## Package Sources

Packages resolve through explicit Package Sources during World Preparation, before world
construction, and land in the Render Environment as in-memory Package Bundles. Only an
explicitly configured native lazy source can resolve packages mid-render.
Sources compose in ordered chains and can be gated by an allowlist/denylist
`PackagePolicy`.

The whole package layer lives in the [`typst-package-source`] crate, a typst-syntax-tier
dependency, so package tooling (registries, proxies, vendoring, serverless workers) compiles
without the Typst compiler. The crate is re-exported as `typst_embed::typst_package_source`:

[`typst-package-source`]: https://crates.io/crates/typst-package-source

```rust
use typst_embed::{
    GatedPackages, MemoryPackages, PackageBundle, PackagePolicy, SyncPackageSource,
};

let bundle = PackageBundle::builder("@preview/example:1.0.0".parse().expect("spec should parse"))
    .file("typst.toml", "[package]\nname = \"example\"\nversion = \"1.0.0\"\nentrypoint = \"lib.typ\"\n")
    .file("lib.typ", "#let answer = 42")
    .build()
    .expect("package bundle should be valid");
let source = GatedPackages::new(
    MemoryPackages::new([bundle]).expect("package source should be valid"),
    PackagePolicy::deny_all().allow("@preview/example".parse().expect("pattern should parse")),
);

let resolved = source.resolve_sync(&"@preview/example:1.0.0".parse().expect("spec should parse"))
    .expect("allowed package should resolve");
```

Available sources:

- `MemoryPackages`: explicit in-memory Package Bundles.
- `PackageBundle::from_tar_gz` (feature `archive`, wasm-safe): parse verbatim Typst Universe
  `.tar.gz` archives, typically embedded with `include_bytes!`. Use `PackageArchive`
  for custom limits or to read the files before assigning a spec.
- `FsPackages` (feature `fs-packages`, re-exported from typst-kit): unpacked packages from a
  Typst CLI-style package directory, including the system data and cache directories.
- `SystemPackages` (feature `fs-packages`, re-exported from typst-kit): the full Typst CLI
  resolution chain as one source: data directory, then cache directory, then a Typst Universe
  download stored into the cache.
- `RegistryPackages` (feature `download`): download from Typst Universe or a mirror through a
  typst-kit `Downloader`, optionally retaining downloads in an `FsPackages` cache. Missing
  versions of known packages report `VersionNotFound` with the latest version from the package
  index, like typst-cli. The `rustls-downloader` and `system-downloader` features each
  provide a built-in native HTTPS downloader, over rustls and over the OS TLS stack.
- `vendor_package_archives` (feature `vendor`): pre-download verbatim archives for embedding.

The async `PackageSource` trait is the World Preparation seam. Enable `browser` on
`typst-package-source` for `FetchPackageSource` on wasm32, or use the `diotypst`
`archive` re-export. `SyncPackageSource` additionally supports the opt-in
`lazy-packages` mid-render resolution.

## Project Packs

For the pack examples, use this dependency instead:

```toml
[dependencies]
typst-embed = { version = "0.11", features = ["pack"] }
```

The `pack` feature (wasm-safe) reads and writes Project Packs: single-file `.typk` archives of a
whole Typst Project defined by the
[`typst-pack`](https://docs.rs/typst-pack) crate. A pack carries the project
files, exact package-tree and font-container requirements, and any vendored resources, so it
converts straight into this crate's domain types:

```rust
# #[cfg(feature = "pack")]
# {
use typst_embed::{Project, ProjectPack};

let pack = ProjectPack::builder(Project::from_source("= Portable"))
    .build()
    .expect("pack should be valid");
let bytes = pack.to_bytes().expect("pack should serialize");

let pack = ProjectPack::from_bytes(&bytes).expect("pack should parse");
let environment = pack
    .render_environment()
    .expect("pack environment should be valid");

assert_eq!(pack.project().root_path().get_without_slash(), "main.typ");
# let _ = environment;
# }
```

`ProjectPack::render_environment` is the self-contained shortcut: it installs vendored packages
and embedded fonts, and reports any external requirement that remains. When an app already has a
Render Environment containing deliberately unvendored resources, use
`pack.render_environment_from(&base)`. The base supplies exact package and font fulfillments plus
the Render Date and System Inputs; undeclared ambient resources do not enter the result.

`ProjectPack::environment_builder` is the extensible path for supplying Package Bundles, font
containers, or Render Context separately. `ProjectPackBuilder::external_package_bundle` and
`ProjectPackBuilder::external_font_file` inspect complete resources to establish their SHA-256
identities without storing their bytes in the archive. Fonts are packed and required as whole
containers: every face of a packed font file or collection is available to the document.

Packs use format version 2. Archives written by typst-pack 0.5 or earlier (format version 1) are
rejected rather than migrated; recreate them from their Typst Projects.

### Checking packages as they arrive

While editing, check a manual upload before installing it, or wrap the application's
async source once before handing it to package preparation or a live session:

```rust
# #[cfg(feature = "pack")]
# {
use std::sync::Arc;
use typst_embed::{MemoryPackages, PackageBundle, Project, ProjectPack};

let bundle = PackageBundle::builder("@demo/badge:0.1.0".parse().expect("valid spec"))
    .file("lib.typ", "#let badge = [New]")
    .build()?;
let pack = ProjectPack::builder(Project::from_source("Draft"))
    .external_package_bundle(bundle.clone())
    .build()?;

pack.verify_package(&bundle)?;
let source = pack.checked_source(Arc::new(MemoryPackages::new([bundle])?));
# assert!(pollster::block_on(source.resolve(&pack.external_packages()[0])).is_ok());
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

Both paths check the exact tree of a matching external requirement, including
the name and version in `typst.toml` if present. Other requirements can still be
missing. New imports without a matching requirement pass through unchecked, so
keep your package policy in place. The wrapper always checks the requested spec,
even for a pack with no external packages. Use `pack.verify_external_packages(&env)`
to require **all** external packages, or `pack.render_environment_from(&env)`
to build a complete environment with exact packages and fonts.

### Resolving fonts while editing

The strict environment builder checks packages first and stops at the first
missing requirement. `pack.resolve_fonts` works independently of packages. It
returns an explicit `FontSet` and **all** missing external font containers in
pack order. An editor can preview the available subset with warnings; an app
that requires exact fonts can reject that preview and show the missing digests.

Pass the complete current project font list, starting with `pack.font_files()`.
Omitting an embedded container removes it even if the host offers it. An
external requirement survives omission: the exact file must come from the
project or the host. Matching uses SHA-256 of the whole file, never family
names or manifest face counts. The set keeps every readable face in pack
order, then appends new project files once in upload order. Unrelated host
fonts stay out. If you want ordinary host defaults for projects without
external font pins, skip this restriction for those projects.

```rust
# #[cfg(feature = "pack")]
# {
# use typst_embed::{Project, ProjectPack, RenderEnvironment};
# let file = typst_assets::fonts().next().unwrap();
# let pack = ProjectPack::builder(Project::from_source("Draft"))
#     .external_font_file(file).build()?;
# let host = RenderEnvironment::builder().font_set(typst_embed::FontSet::empty()).build()?;
let mut current = pack.font_files().to_vec(); // update on additions and removals
// Check bundles at ingress, including those from a one-shot host environment.
for bundle in host.package_bundles() {
    pack.verify_package(bundle)?;
}
let (available, missing) = pack.resolve_fonts(
    current.iter().map(Vec::as_slice), host.font_set(),
)?;
// Keep the host's packages, inputs and date. The app supplies project overrides.
let preview = host.to_builder().font_set(available).build()?;
for pin in &missing {
    // Request the exact file; families are only hints.
    let digest: String = pin.container_digest().iter().map(|b| format!("{b:02x}")).collect();
    eprintln!("Missing {:?} (SHA-256: {digest})", pin.families());
}
# assert_eq!(missing.len(), 1);
# let world = preview.world(pack.project().clone())?;
# current.push(file.to_vec());
# let (expected, missing) = pack.resolve_fonts(current.iter().map(Vec::as_slice), host.font_set())?;
# assert!(missing.is_empty());
# assert_ne!(world.environment().font_set(), &expected);
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

For export, resolve again when the project files or trusted host change,
including edits made before the next UI update. Inside the current layout
query, require `missing.is_empty()` **and**
`layout.world().environment().font_set() == &expected`, where `expected` is
the set for those independent, current inputs. This catches a direct driver
replacement, including reordered or extra fonts. Recheck the accepted generation
and inputs after awaiting the result. A previous successful resolution cannot
authorize reuse. A fresh one-shot export can still use independently verified
inputs. Apply the same package checks and other export policies on both paths.

### Editing a pack

Keep the imported `ProjectPack`. An untouched `from_bytes` → `to_bytes` round trip
returns the original archive byte for byte. To save edits, replace the whole project,
including any assets and the entrypoint. This retains the metadata, embedded resources,
font order and exact external requirements without fetching anything:

```rust
# #[cfg(feature = "pack")]
fn revise(bytes: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let pack = typst_embed::ProjectPack::from_bytes(bytes)?;
    let mut project = pack.project().clone();
    project.set_file("book.typ", "= Second edition")?;
    project.set_main("book.typ")?;
    let metadata = pack.metadata().cloned().unwrap_or_default().with_name("Book");
    let edited = pack.with_project(project)?.with_metadata(Some(metadata));
    Ok(edited.to_bytes()?)
}
```

Edits use the current encoder. `with_metadata(None)` clears the metadata; changing
metadata alone changes the archive but not `pack.as_pack().identity()`. Project edits
can leave requirements stale or incomplete. Fulfilling an external requirement at
render time checks the exact digest and does not change the pack.

### Saving dependency edits

Use `reconcile_dependencies` to keep **all external requirements** and edit
the embedded resources. Start with `pack.package_bundles()` and `pack.font_files()`.
Pass the complete current lists, including any exact fulfillments. Omission
removes an embedded resource. Package specs must be unique; a changed tree at
an embedded spec replaces it. External specs are always checked, even on a
no-op. Fonts follow `resolve_fonts`: keep surviving order and dispositions,
then append distinct new uploads once. Host fonts only supply exact matches.

An editor can save world overrides and unshadowed downloads still installed
by its driver. From the rest of the environment take only external pins:

```rust
# #[cfg(feature = "pack")]
# {
use typst_embed::{PackageBundle, ProjectPack, ProjectPackError, ProjectWorld};

fn save_editor(
    original: &ProjectPack, world: &ProjectWorld,
    resolved: &[PackageBundle], fonts: &[Vec<u8>],
) -> Result<Vec<u8>, ProjectPackError> {
    let host = world.environment();
    let mut selected = world.package_overrides().clone();
    for bundle in resolved {
        if selected.get(bundle.spec()).is_none()
            && host.package_bundle(bundle.spec()) == Some(bundle)
        {
            selected.upsert(bundle.clone());
        }
    }
    for spec in original.external_packages() {
        if selected.get(spec).is_none() && let Some(bundle) = host.package_bundle(spec) {
            selected.upsert(bundle.clone());
        }
    }
    original.clone().with_project(world.project().clone())?
        .reconcile_dependencies(selected.bundles(), fonts.iter().map(Vec::as_slice), host.font_set())?
        .to_bytes()
}
# }
```

A form application can instead pass only its model's packages and current
font files, with built-ins as candidates (`FontSet::empty()` for none).
Assemble the project with its assets and form files first. Keep reserved
path checks and metadata decisions, including preserving authors, in the app:

```rust
# #[cfg(feature = "pack")]
# {
use std::sync::Arc;
use typst_embed::{FontSet, PackageBundle, Project, ProjectPack, ProjectPackError, ProjectPackMetadata};

fn save_form(
    original: &ProjectPack, project: Project, metadata: Option<ProjectPackMetadata>,
    packages: &[PackageBundle], fonts: &[Arc<[u8]>], builtins: &FontSet,
) -> Result<Vec<u8>, ProjectPackError> {
    original.clone().with_project(project)?.with_metadata(metadata)
        .reconcile_dependencies(packages, fonts.iter().map(AsRef::as_ref), builtins)?
        .to_bytes()
}
# }
```

Fulfillment, duplicate font bytes and package file reordering alone preserve
the original archive. File or metadata edits need no missing resources.
Adding, replacing or removing a dependency requires **every** retained pin's
exact bytes. If any are unavailable, or rebuilding would change a foreign
font's face listing, the operation fails. Keep the original and retry with
corrected inputs. For other policies:

- To **replace** dependencies, `pack.replace_dependencies()` starts a builder with
  the same project and metadata and **no dependencies**. Add every resource to keep,
  supplying complete bytes even for external declarations. Omitted resources are
  removed; `pack.replace_dependencies().build()?` removes all dependencies.
- To **rediscover** dependencies, run `typst_pack::create` explicitly with the
  desired resources and compilation inputs. Convert the resulting validated `Pack`
  with `ProjectPack::try_from(pack)?` without a serialization step.

## Overlays

Overlays shadow exact resources before delegating unresolved requests to the base world. Project files match by project path, package bundles match by exact package spec, and overlay render dates only affect calls through that overlay.

```rust
use typst_embed::{ProjectWorld, WorldOverlay};

# let project = typst_embed::Project::from_source("Base");
# let environment = typst_embed::RenderEnvironment::builder().build().unwrap();
# let base = ProjectWorld::new(project, environment).unwrap();
let overlay = WorldOverlay::new(base)
    .source_file("preview.typ", "Overlay main")?
    .main("preview.typ")?;
# Ok::<_, typst_embed::ProjectValidationError>(())
```

## Related Crates

- [`typst-package-source`](https://crates.io/crates/typst-package-source): the
  package-acquisition tier, re-exported here in full.
- [`diotypst`](https://crates.io/crates/diotypst): the Dioxus-facing crate built on this
  one; it re-exports the whole `typst-embed` API.

See the [Typkit README](https://github.com/sagikazarmark/typkit) for the full
documentation, design terminology, and live examples.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/sagikazarmark/typkit/blob/main/LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](https://github.com/sagikazarmark/typkit/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

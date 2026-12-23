# diotypst

[![crates.io](https://img.shields.io/crates/v/diotypst?style=flat-square)](https://crates.io/crates/diotypst)
[![docs.rs](https://img.shields.io/docsrs/diotypst?style=flat-square)](https://docs.rs/diotypst)

**Typst integration primitives for Dioxus apps.**

Rendering is explicit end to end: a reusable Render Environment supplies Package Bundles, Font Set, render date, and System Inputs; combining it with a Typst Project produces a Complete Project World consumed by the rendering layer. Nothing reads the host filesystem or fetches packages implicitly.

## Install

```toml
[dependencies]
diotypst = { version = "0.11", features = ["bundled-fonts", "pdf"] }
```

## Quick Start

The smallest complete flow is: create a Typst Project, render it inside an explicit Render Environment, and use the Render Artifact.

```rust
# #[cfg(all(feature = "bundled-fonts", feature = "pdf"))]
# {
use diotypst::{render_pdf, RenderEnvironment, Project};

let project = Project::from_source("= Title\n\nHello from Typst.");
let environment = RenderEnvironment::builder()
    .build()
    .expect("render environment should be valid");

let pdf = render_pdf(&project, &environment).expect("PDF render should succeed");

assert!(pdf.bytes().starts_with(b"%PDF-"));
# }
```

## Feature Flags

- `pdf`, `page-images`, `html`: opt-in Render Capabilities, forwarded to typst-embed; see
  its feature docs.
- `bundled-fonts`: include Typst's standard text, math, and monospace fonts. Omit it
  when the application provides an explicit `FontSet` at runtime.
- `dioxus` (default): the Dioxus-facing render API: Render Sessions, the `Typst`
  component, and `TypstProvider`. Turn it off with `default-features = false` for
  server-only or non-Dioxus builds.
- `live`: enables `dioxus` and `typst-session/driver` for [live pages](#live-pages)
  and [textarea offsets](#textarea-offsets-and-carets). No downloader, bundled
  fonts, pack, PDF or raster exporter required.
- `geometry`: enables `live` and `typst-session/geometry` for lazy glyph, caret
  and selection queries through `diotypst::typst_session`.
- `serde`: serializable projects, environments, and Package Policies.
- `server`: the Axum-compatible Server Render Route and package proxy router.
- `archive` (wasm-safe): parse verbatim Typst Universe `.tar.gz` archives into Package
  Bundles. On wasm32 this also re-exports `FetchPackageSource` from
  `typst-package-source` (its `browser` feature).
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

## Stable Flows

### Create A Typst Project

A Typst Project is one root Typst entrypoint plus the explicit Project Files available to that entrypoint. Rendering happens through an explicit Project World: the renderer sees only the Typst Project, prepared Package Bundles, the configured Font Set, and the configured Render Date. It does not read the host filesystem or fetch packages from the network implicitly.

```rust
use diotypst::Project;

let project = Project::builder("main.typ")
    .source_file("main.typ", "= Main\n\n#include \"chapters/intro.typ\"")
    .source_file("chapters/intro.typ", "Included from the project.")
    .build()
    .expect("project should be valid");

assert_eq!(project.root_path().get_without_slash(), "main.typ");
assert_eq!(
    project.file_bytes("chapters/intro.typ"),
    Some("Included from the project.".as_bytes())
);
```

### Configure The Render Environment

`RenderEnvironment` carries non-source rendering context. With the `bundled-fonts` feature it defaults to Typst's standard fonts; otherwise its default Font Set is empty. The default Render Date is `2026-07-01`. Configure it when the application needs a specific Font Set, Render Date, or prepared Package Bundle.

Packages are explicit too. Use exact package versions such as `@preview/example:1.2.3`; non-exact or `latest` references are rejected before rendering.

```rust
use diotypst::{PackageBundle, PackageSpec, RenderDate, RenderEnvironment};
use std::str::FromStr;

let spec = PackageSpec::from_str("@preview/example:1.2.3")
    .expect("exact package spec should parse");
let bundle = PackageBundle::builder(spec.clone())
    .file(
        "typst.toml",
        b"[package]\nname = \"example\"\nversion = \"1.2.3\"\nentrypoint = \"lib.typ\"\n".to_vec(),
    )
    .file("lib.typ", b"#let answer = [Imported explicitly.]".to_vec())
    .build()
    .expect("package bundle should be valid");
let render_date = RenderDate::from_ymd(2024, 1, 2).expect("date should be valid");

let environment = RenderEnvironment::builder()
    .package_bundle(bundle)
    .render_date(render_date)
    .build()
    .expect("render environment should be valid");

assert!(environment.package_bundle(&spec).is_some());
assert_eq!(environment.render_date(), render_date);
```

Use package dependency observation as a preflight aid for cache warming or template validation. Observed packages come from one compile pass; they do not replace a template's declared package list.

```rust
# #[cfg(feature = "html")]
# {
use diotypst::{
    observe_package_dependencies, PackageDependencyTarget, RenderEnvironment, Project,
};

let project = Project::from_source(
    "#import \"@preview/example:1.2.3\": answer\n#answer",
);
let environment = RenderEnvironment::builder()
    .build()
    .expect("render environment should be valid");

let observation = observe_package_dependencies(
    &project,
    &environment,
    PackageDependencyTarget::Html,
)
.expect("project should be valid enough for preflight");

assert_eq!(observation.packages()[0].to_string(), "@preview/example:1.2.3");
assert!(!observation.compile_succeeded());
# }
```

### Prepare Packages Through A Package Source

`prepare_packages` runs Package Preparation during World Preparation: it preflight-compiles the Typst Project, resolves the observed packages through an explicit Package Source, and repeats until nothing is missing (packages can import further packages). Sources include in-memory bundles, embedded `.tar.gz` archives (feature `archive`), package directories (feature `fs-packages`), and Typst Universe downloads (feature `download`); gate any source with an allowlist/denylist `PackagePolicy`.

```rust
# #[cfg(feature = "html")]
# {
use diotypst::{
    prepare_packages, GatedPackages, MemoryPackages, PackageBundle, PackageDependencyTarget,
    PackagePolicy, PreparePackagesOptions, RenderEnvironment, Project,
};

let bundle = PackageBundle::builder("@preview/example:1.2.3".parse().expect("spec should parse"))
    .file(
        "typst.toml",
        b"[package]\nname = \"example\"\nversion = \"1.2.3\"\nentrypoint = \"lib.typ\"\n".to_vec(),
    )
    .file("lib.typ", b"#let answer = [Prepared explicitly.]".to_vec())
    .build()
    .expect("package bundle should be valid");
let source = GatedPackages::new(
    MemoryPackages::new([bundle]).expect("package source should be valid"),
    PackagePolicy::deny_all().allow("@preview/example".parse().expect("pattern should parse")),
);
let project = Project::from_source("#import \"@preview/example:1.2.3\": answer\n#answer");
let environment = RenderEnvironment::builder()
    .build()
    .expect("render environment should be valid");

let preparation = tokio::runtime::Builder::new_current_thread()
    .build()
    .expect("runtime should build")
    .block_on(prepare_packages(
        &project,
        &environment,
        PackageDependencyTarget::Html,
        &source,
        PreparePackagesOptions::new(),
    ))
    .expect("preparation should run");

assert!(preparation.fixed_point());
let environment = preparation.into_environment();
# }
```

Unresolved packages are recorded per spec instead of failing preparation; the subsequent render surfaces Typst's own package diagnostics. On the web, `FetchPackageSource` (feature `archive`) downloads archives with the browser `fetch` API, either directly from a registry or through the fullstack package proxy (`server_package_proxy_router`, feature `server`), which enforces its Package Policy server-side. A Render Session (feature `dioxus`) runs this loop reactively with per-package progress.

### Render An Artifact

Use the typed helpers when the format is fixed, or `render_artifact` when a Dioxus UI lets the user choose between PDF, Page Images, and semantic HTML.

```rust
# #[cfg(all(
#     feature = "bundled-fonts",
#     feature = "html",
#     feature = "page-images"
# ))]
# {
use diotypst::{
    render_artifact, PageImageOptions, RenderArtifact, RenderEnvironment, RenderFormat,
    Project,
};

let environment = RenderEnvironment::builder()
    .build()
    .expect("render environment should be valid");

let html_project = Project::from_source("= Title\n\nHello from Typst.");
let html_artifact = render_artifact(&html_project, &environment, RenderFormat::Html)
    .expect("HTML render should succeed");
let RenderArtifact::Html(html) = html_artifact else {
    panic!("expected HTML artifact");
};

assert!(html.as_str().starts_with("<!DOCTYPE html>"));
assert!(html.as_str().contains("<p>Hello from Typst.</p>"));

let page_project = Project::from_source("First page.\n#pagebreak()\nSecond page.");
let page_artifact = render_artifact(
    &page_project,
    &environment,
    RenderFormat::PageImages(PageImageOptions::default()),
)
.expect("Page Image render should succeed");
let RenderArtifact::PageImages(images) = page_artifact else {
    panic!("expected Page Images artifact");
};

assert_eq!(images.page_count(), 2);
assert!(images
    .page(0)
    .expect("first page image should exist")
    .bytes()
    .starts_with(b"\x89PNG\r\n\x1a\n"));
# }
```

### Render A Complete Typst World

Use the raw world helpers when the application already owns a complete Typst `World`, or when it wants to derive one from a reusable Render Environment and apply explicit overlays before rendering.

```rust
# #[cfg(all(feature = "bundled-fonts", feature = "html"))]
# {
use diotypst::{render_html_world, RenderEnvironment, Project, WorldOverlay};

let project = Project::builder("main.typ")
    .source_file("main.typ", "#include \"content.typ\"")
    .source_file("content.typ", "Base content.")
    .build()
    .expect("project should be valid");
let environment = RenderEnvironment::builder()
    .build()
    .expect("render environment should be valid");
let base_world = environment.world_builder(project).html().build()
    .expect("Project World should be valid");
let world = WorldOverlay::new(base_world)
    .source_file("content.typ", "Overlay content.")
    .expect("overlay path should be valid");

let html = render_html_world(&world).expect("overlay world should render");

assert!(html.as_str().contains("<p>Overlay content.</p>"));
# }
```

### Keep Render State And Prepare Downloads

`RenderState` keeps the latest successful Render Artifact as a Stale Artifact when a later render fails. `DownloadFile` prepares downloadable bytes from the current or stale artifact. PDF and Page Images are downloadable; HTML artifacts are preview-only and cannot be downloaded.

```rust
# #[cfg(all(
#     feature = "bundled-fonts",
#     feature = "html",
#     feature = "page-images",
#     feature = "pdf"
# ))]
# {
use diotypst::{
    render_artifact, DownloadError, DownloadFile, PageImageOptions, RenderEnvironment,
    RenderFormat, RenderState, RenderStatus, Project,
};

let environment = RenderEnvironment::builder()
    .build()
    .expect("render environment should be valid");

let mut pdf_state = RenderState::new();
pdf_state.update(render_artifact(
    &Project::from_source("= Current\n\nStill downloadable."),
    &environment,
    RenderFormat::Pdf,
));
pdf_state.update(render_artifact(
    &Project::from_source("#let broken ="),
    &environment,
    RenderFormat::Pdf,
));

let pdf_download = DownloadFile::from_render_artifact_state("document.pdf", &pdf_state)
    .expect("stale PDF artifact should be downloadable");

assert_eq!(pdf_state.status(), RenderStatus::Stale);
assert_eq!(pdf_download.media_type(), "application/pdf");
assert!(pdf_download.bytes().starts_with(b"%PDF-"));

let mut page_state = RenderState::new();
page_state.update(render_artifact(
    &Project::from_source("First page.\n#pagebreak()\nSecond page."),
    &environment,
    RenderFormat::PageImages(PageImageOptions::default()),
));

let page_download = DownloadFile::from_render_artifact_state("pages.zip", &page_state)
    .expect("Page Images artifact should be downloadable as an archive");

assert_eq!(page_download.media_type(), "application/zip");
assert!(page_download.bytes().starts_with(b"PK\x03\x04"));

let mut html_state = RenderState::new();
html_state.update(render_artifact(
    &Project::from_source("= Preview Only"),
    &environment,
    RenderFormat::Html,
));

let error = DownloadFile::from_render_artifact_state("document.html", &html_state)
    .expect_err("HTML artifacts are not downloadable");

assert_eq!(error, DownloadError::UnsupportedArtifact);
# }
```

### Pack A Project Into A Portable Archive

Enable `pack` (wasm-safe) to read and write `.typk` archives through `typst-embed`'s
`ProjectPack` adapter. [`typst-pack`](https://docs.rs/typst-pack) defines the format:
project files, exact package-tree and font-container requirements, and any embedded
resources. A self-contained pack can render offline in another app. A vendored
Typst Universe archive (`.tar.gz`) carries just one package.

```rust
# #[cfg(all(feature = "bundled-fonts", feature = "html", feature = "pack"))]
# {
use diotypst::{render_html, DownloadFile, PackageBundle, ProjectPack, Project};

let project = Project::from_source("#import \"@preview/example:1.2.3\": answer\n#answer");
let bundle = PackageBundle::builder("@preview/example:1.2.3".parse().expect("spec should parse"))
    .file(
        "typst.toml",
        b"[package]\nname = \"example\"\nversion = \"1.2.3\"\nentrypoint = \"lib.typ\"\n".to_vec(),
    )
    .file("lib.typ", b"#let answer = [Vendored in the pack.]".to_vec())
    .build()
    .expect("package bundle should be valid");

let pack = ProjectPack::builder(project)
    .package_bundle(bundle)
    .build()
    .expect("pack should be valid");
let download = DownloadFile::from_project_pack("project.typk", &pack)
    .expect("pack should serialize");

// Load a pack back anywhere, including wasm, and render fully offline.
let pack = ProjectPack::from_bytes(download.bytes()).expect("pack should parse");
let environment = pack
    .render_environment()
    .expect("pack environment should be valid");
let html = render_html(pack.project(), &environment).expect("pack should render offline");

assert!(html.as_str().contains("Vendored in the pack."));
# }
```

`ProjectPack::render_environment` is the self-contained shortcut. For deliberately unvendored resources, `pack.render_environment_from(&base)` uses matching packages and fonts from an existing Render Environment, verifies their exact identities, preserves its Render Date and System Inputs, and excludes undeclared ambient resources. `ProjectPack::environment_builder` accepts Package Bundles, font containers, and Render Context separately for custom preparation flows. `ProjectPackBuilder::external_package_bundle` and `ProjectPackBuilder::external_font_file` establish external resource identities (SHA-256) without storing their bytes in the pack. Fonts are packed and required as whole containers. Packs use format version 2; archives written by typst-pack 0.5 or earlier are rejected rather than migrated.

To save edits, keep the imported pack and call `pack.with_project(project)?.to_bytes()?`.
This preserves metadata and exact requirements even when external resources are unavailable.
See [editing a pack](https://docs.rs/typst-embed/latest/typst_embed/#editing-a-pack) for metadata edits and
dependency replacement.

## Dioxus And Server Flows

Render Capabilities are opt-in features forwarded to typst-embed: `pdf`, `page-images`, and
`html`, so an HTML-preview wasm build without `pack` can omit the PDF exporter and the raster renderer;
requesting an absent capability is an explicit `RenderError::UnsupportedFormat`, never a
silent fallback.

Enable the `dioxus` feature to use the Dioxus-facing render API. `use_render_session` is the main entry point, and it is declarative: because rendering is deterministic (explicit Render Environment, explicit Font Set, fixed Render Date), a Render Session is reactive memoization of a pure function. It renders synchronously on mount, retains the Project World and its parsed source slots across project edits, re-renders whenever the Typst Project, view, or Render Environment it is given changes, runs World Preparation through the configured Package Source (degrading to missing-package diagnostics instead of blocking, then re-rendering when the resolved Package Bundles land), and retains the last good artifact as a Stale Artifact when newer source has errors. Environment or HTML/paged target changes rebuild the Project World; source-only changes update it incrementally.

The Render Policy is the caller's signal wiring: the session renders whatever value reaches it, so the app decides what reaches it. Pass a signal committed on a button press for explicit rendering, or a debounced signal (for example [`dioxus-sdk-time`](https://crates.io/crates/dioxus-sdk-time)'s `use_debounce`) for live preview. Keep the _live_ signal on the editor widget and feed the session the committed or debounced one; rendering is synchronous CPU work, so avoid raw keystrokes for non-trivial documents. `TypstProvider` supplies shared defaults (Render Environment, Package Source), each overridable per session through `RenderSessionOptions`. The high-level `Typst` component is a thin view over a session. `TypstWorld` and `use_world_render` are the lower declarative seam for an application that already owns a Complete Typst World; they perform no World Preparation or composition. `use_typst_render` remains the imperative headless escape hatch.

These components use Dioxus 0.7 and the `dioxus` and `html` features of `diotypst`.

```rust,no_run
# #[cfg(all(feature = "dioxus", feature = "html"))]
# mod example {
use dioxus::prelude::*;
use diotypst::{Project, RenderEnvironment, SharedWorld, TypstView, TypstWorld};

#[component]
fn Preview() -> Element {
    let world = RenderEnvironment::default()
        .world_builder(Project::from_source("= Preview"))
        .html()
        .build().expect("valid project");

    rsx! {
        TypstWorld {
            world: SharedWorld::new(world),
            view: TypstView::Html,
        }
    }
}
# }
```

```rust,no_run
# #[cfg(all(feature = "dioxus", feature = "html"))]
# mod example {
use dioxus::prelude::*;
use diotypst::{Typst, TypstInput, TypstProvider, TypstProviderDefaults, TypstView};

#[component]
fn App() -> Element {
    let defaults = TypstProviderDefaults::default();

    rsx! {
        TypstProvider { defaults,
            Typst {
                input: TypstInput::source("= Hello\n\nRendered by the Typst component."),
                view: TypstView::Html,
            }
        }
    }
}
# }
```

```rust,no_run
# #[cfg(all(feature = "dioxus", feature = "html"))]
# mod example {
use dioxus::prelude::*;
use diotypst::{RenderSessionOptions, TypstInput, TypstView, use_render_session};

#[component]
fn Editor() -> Element {
    let mut editor = use_signal(|| String::from("= Draft"));
    let mut committed = use_signal(|| editor());
    let session = use_render_session(
        TypstInput::source(committed()),
        TypstView::Html,
        RenderSessionOptions::new(),
    );
    let status = session.state().read().state().status();
    rsx! {
        textarea { value: editor(), oninput: move |event| editor.set(event.value()) }
        button { onclick: move |_| committed.set(editor()), "Render" }
        "Status: {status:?}"
    }
}
# }
```

`session.preparation()` exposes per-package progress. Use `restart_preparation()`
on a mutable session handle to retry failures.

Enable `server` and the desired export features to mount a Server Render Route
at `/typst/render-download` with Axum 0.8:

```rust
# #[cfg(feature = "server")]
let router: axum::Router = axum::Router::new().merge(diotypst::server_render_download_router());
```

The route accepts a `ServerRenderRequest` containing a Typst Project, a Render Environment, the requested download format, and a suggested filename; with the `serde` feature the project and environment are validated while deserializing the request. It renders through an explicit Project World and returns downloadable PDF (`application/pdf`), Page Image (`image/png`), or Page Image Archive (`application/zip`) responses. HTML artifacts are rejected as unsupported downloads.

### Live pages

Use `diotypst` with `features = ["live", "bundled-fonts"]` and Dioxus 0.7.
Keep the `Driver` with the project. Each mounted panel can subscribe independently,
or pass one `ReadSignal<LivePreview>` down to share encoded images too.

```rust,no_run
# #[cfg(feature = "live")]
# mod example {
use diotypst::{LivePage, PageZoom, Project, RenderEnvironment, use_live_preview, use_live_session};
use diotypst::typst_session::{Driver, Session};
use dioxus::prelude::*;

#[component]
fn App() -> Element {
    let driver = use_live_session(|| {
        let project = Project::from_source("First\n#pagebreak()\nSecond");
        Session::new(RenderEnvironment::default().world(project).unwrap())
    });
    rsx! {
        Panel { driver: driver.clone(), zoom: PageZoom::FitWidth }
        Panel { driver, zoom: PageZoom::Scale(0.5) }
    }
}

#[component]
fn Panel(driver: Driver, zoom: PageZoom) -> Element {
    let preview = use_live_preview(&driver);
    let view = preview.read();
    rsx! {
        if view.state.is_stale() { "Out of date" }
        for page in view.pages.iter() {
            LivePage { key: "{page.index}", page: page.clone(), zoom }
        }
    }
}
# }
```

`use_live_session` runs its initializer once, compiles dirty inputs synchronously
for first paint and SSR, then starts the driver. Already have a `Driver`? Go
straight to `use_live_preview(&driver)`. It reads `driver.state()` synchronously
and never compiles. For synchronous external first paint call `session.compile()`
before `Driver::new(session)` or `Driver::with_packages(session, source)`.
Use only that driver's package loop. Send edits through `driver.update`; dropping
one panel releases its subscription. The last handle drop or `driver.shutdown()`
ends the session. Replacing the driver prop switches subscriptions.

Each `LivePage` renders a non-draggable SVG **image**, with a positioned parent
for children. Give it a `class`, supply a toolbar and choose `PageZoom::FitWidth`,
`FitPage` (a size container), or `Scale(1.0)` for 96 CSS pixels per inch.
`page.overlay_style(x, y, width, height)` uses image points, including bleed;
pass `None` for a CSS-sized dimension. Use `pointer-events:none` on passive
markers. To preserve editor focus, pass
`onmousedown: move |event: MouseEvent| event.prevent_default()`.
`onclick` delivers `PageClick { generation, point, modifiers }` only
for current pages. Call `layout.jump_from_click(click.point)` inside
`driver.query(click.generation, …)` and discard rejected queries. Convert
[source jumps](#textarea-offsets-and-carets) before returning a selection. Similarly gate
exports on `view.state.current_generation()` and use the exact queried layout.
See the [two-view demo](https://github.com/sagikazarmark/typkit/blob/main/demo/src/examples/live.rs) for edits, navigation,
overlays, and single or multipage SVG downloads.

### Textarea offsets and carets

With `live`, convert a textarea's UTF-16 selection offsets to UTF-8 bytes at
the UI boundary. Pass the **original project text** in both directions. CRLF
and lone CR each display as one LF. A leading byte order mark (BOM) counts
as one UTF-16 unit and three UTF-8 bytes.

```rust
# #[cfg(feature = "live")]
# {
use diotypst::textarea::{byte_index, utf16_index};

let text = "\u{feff}😀\r\nDraft";
assert_eq!(byte_index(text, 4), 9); // before D
assert_eq!(utf16_index(text, 9), 4);
# }
```

For caret geometry on the existing driver, enable `geometry` (includes `live`):

```toml
[dependencies]
diotypst = { version = "0.11", features = ["geometry"] }
```

Capture the original text and selection together. Check the displayed
generation's **file bytes**, since `layout.source(&path)?.text()` omits one
leading BOM.

```rust
# #[cfg(feature = "geometry")]
# {
use diotypst::typst_session::{Caret, Driver, Generation};

async fn marker(
    driver: &Driver, displayed: Generation, path: String, text: String, utf16: usize,
) -> Option<Caret> {
    let byte = diotypst::textarea::byte_index(&text, utf16);
    driver.query(displayed, move |layout| {
        if layout.world().project().file_bytes(&path)? != text.as_bytes() {
            return None;
        }
        layout.caret_for_cursor(&path, byte)
    }).await.flatten()
}
# }
```

After awaiting, recheck the project, displayed generation and cursor. Use
`caret.page` as the zero-based page index and pass `caret.x`, `caret.top`,
`None` and `Some(caret.bottom - caret.top)` to `page.overlay_style`.
An approximate caret (`exact == false`) uses the preceding glyph. For
selection rectangles, query `layout.glyphs().selection(file, start..end)`
with the file ID from `layout.source(&path)?.id()` and a project byte range.
All glyph offsets already count the BOM. If you want a baseline when there is
no glyph caret, try `layout.positions_for_cursor(&path, byte)` with the same
byte inside the same query. There is no cursor position before a leading BOM.

In the other direction, `Jump::Source` offsets index the **parsed** source.
Use them directly for syntax lookup. To reveal a project hit in a textarea,
convert once inside the checked query, using the hit file's own text (which
may be an include). Package sources have no project offset.

```rust
# #[cfg(feature = "live")]
# {
use diotypst::typst_session::{Jump, Layout, PagePoint};

fn textarea_hit(layout: Layout<'_>, point: PagePoint) -> Option<(String, usize)> {
    let Jump::Source { source, offset } = layout.jump_from_click(point)? else {
        return None;
    };
    let file = source.id();
    let byte = layout.project_offset(file, offset)?;
    let path = file.vpath().get_without_slash();
    let text = std::str::from_utf8(layout.world().project().file_bytes(path)?).ok()?;
    Some((path.to_owned(), diotypst::textarea::utf16_index(text, byte)))
}
# }
```

### Browser resources

`standard_font_names()` iterates Typst's 17 standard font filenames in bundled
order. On wasm32, `load_browser_fonts(standard_font_names().map(|name|
format!("/fonts/{name}"))).await` returns ordered file bytes for
`FontSet::from_font_files`. Alternatively pass your own sequence of asset URLs;
the loader preserves that order and reports failures with the offending URL.
Load optional fallbacks separately. Native apps keep their explicit font policy.

`DownloadFile::from_bytes(filename, media_type, bytes)` accepts app-generated
files. `DownloadFile::from_pages("report", "svg", "image/svg+xml", &pages)`
returns a plain file or a ZIP of numbered pages. Pass either to
`trigger_browser_download(&file)` on wasm32. The original PNG archive API still
always creates a ZIP.

## Demo

The [demo](https://github.com/sagikazarmark/typkit/tree/main/demo) shows the
headless API in a Dioxus app. Try explicit or debounced HTML rendering and
client-side PDF and Page Image Archive downloads. The native fullstack build
also offers server-rendered downloads. The Worker serves the static app and
package proxy.

From the repository root, in its devenv shell:

```bash
just demo-fonts
just demo-css
cd demo
dx serve --fullstack \
  @client --platform web --no-default-features --features web \
  @server --platform server --no-default-features --features server
```

## Related Crates

- [`typst-session`](https://crates.io/crates/typst-session): headless incremental previews and
  navigation, re-exported as `diotypst::typst_session` with `live`.
- [`typst-embed`](https://crates.io/crates/typst-embed): the Dioxus-independent core that
  constructs Project Worlds from explicit Typst Projects, Package Bundles, Font Sets,
  and render dates, and renders them to artifacts. `diotypst` depends on it and
  re-exports its API so Dioxus-facing flows can keep using one import path.
- [`typst-package-source`](https://crates.io/crates/typst-package-source): the
  package-acquisition tier (Package Sources, Bundles, and Policies), re-exported
  through `typst-embed`.

All six Typkit crates share one release version. Re-exported items are part of
this crate's public API. Both `typst-embed` and `typst-package-source` are also
re-exported whole, so anything not
lifted to the root is reachable as `diotypst::typst_embed::…` or
`diotypst::typst_package_source::…` without adding a direct dependency.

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

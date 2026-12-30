# typst-session

[![crates.io](https://img.shields.io/crates/v/typst-session?style=flat-square)](https://crates.io/crates/typst-session)
[![docs.rs](https://img.shields.io/docsrs/typst-session?style=flat-square)](https://docs.rs/typst-session)
[![Rust version](https://img.shields.io/crates/msrv/typst-session?style=flat-square)](https://crates.io/crates/typst-session)

**Incremental Typst previews and source navigation on native targets and WebAssembly.**

Part of [Typkit](https://github.com/sagikazarmark/typkit).

Own one `Session` per project or give it to the optional `Driver`.
The library enables only `ide` and `svg` on `typst-embed`. No UI, scheduler,
pack reader or downloader is required. Supply a prepared `ProjectWorld` with
explicit fonts, inputs, date and package bundles.

## Quick start

In a Rust binary project, add the session and Typst's standard fonts:

```bash
cargo add typst-session
cargo add typst-assets --features fonts
```

In `src/main.rs`, share one layout between two views and then edit the source:

```rust
use typst_session::{Session, PagePoint};
use typst_session::typst_embed::{FontSet, Project, RenderEnvironment};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = RenderEnvironment::builder()
        .font_set(FontSet::from_font_files(typst_assets::fonts()))
        .build()?;
    let mut session = Session::new(env.world(Project::from_source("First draft"))?);
    let report = session.compile();
    assert_eq!(report.errors, 0);

    let left = session.snapshot();
    let right = left.clone(); // same pages and diagnostics
    let generation = right.layout_generation.unwrap();
    let layout = session.layout(generation).unwrap();
    let point = layout.positions_for_cursor("main.typ", 1)[0];
    let hit = layout.jump_from_click(PagePoint { y: point.y - 2.0, ..point });
    assert!(hit.is_some());

    session.edit("main.typ", 6..11, "edition")?;
    assert!(session.layout(generation).is_none());
    assert!(session.snapshot().is_stale());
    session.compile();
    let next = session.snapshot(); // distribute to both views
    assert_ne!(left.layout_generation, next.layout_generation);
    Ok(())
}
```

Run `cargo run` to verify that the edit invalidates the first layout and
the second compilation produces a new generation. See the [two-view
demo](https://typst-demo.dioxus.cc/editor) for the corresponding UI.

Keep the owner outside either viewer. Send edits and clicks back to that owner.
Pass the **displayed** `layout_generation` with each query, even when two
snapshots look identical. `Session::layout` rejects another session's token,
uncompiled edits, failed attempts and older generations. A `Layout` borrows
the session, so it cannot outlive an edit. `Layout::source` returns the exact
incremental source; reparsing the same text can assign different spans.

## Feature flags

| Feature | Default | Description |
|---|:---:|---|
| `driver` | | Batch edits and subscribe to previews on a native thread or browser timers. |
| `geometry` | | Map between page positions, carets and text selections. |

Neither feature is enabled by default. Enable both to query geometry
through a scheduled driver.

## State and reuse

- `Snapshot::revision` counts requested input changes. `report` describes the
  latest completed attempt, with its input revision, distinct generation, timings
  and counts. Before the first attempt it is `None`. `is_dirty()` means a compile
  is needed. A failure updates diagnostics and `missing_packages` but retains the
  last good images; `is_stale()` distinguishes those from an initial failure.
- `set_file` accepts text or binary data. `edit` uses half-open UTF-8 byte ranges.
  `replace_project`, `replace_environment` and `replace_package_overrides` keep
  the incremental world. The owner supplies missing resources and recompiles.
  Compiler warnings are nonfatal; missing glyphs are checked in the final frames.
- Each `RenderedPage` is a distinct zero-based `index` within a snapshot. Use
  the index for a view slot and `image_hash` for image reuse, never as a unique
  occurrence key. `image` shares a `SvgPage` with raw `svg`, `width_pt` and
  `height_pt`; display it as an image. Only the last
  successful set is cached. `set_svg_options` affects both output and reuse.
  Page points are relative to the image, including any bleed.
- `Jump::Source` includes the source (check its file ID for package origin) and
  a byte offset. `Jump::Text` returns a generated run without a source span.
  `Jump::Url` and `Jump::Page` leave link handling to the host.
- For PDF, enable `pdf` on `typst-embed` and call
  `export_pdf(layout.world(), layout.document(), &options)` through the same
  checked borrow. HTML needs its own compilation.

## Project bytes and parsed sources

Use UTF-8 byte boundaries in the **original project file** for `Session::edit`,
`Layout::positions_for_cursor`, `Layout::caret_for_cursor` and all `GlyphIndex`
queries and results, including `Stop::src`. Count both bytes of CRLF and all
three bytes of a leading UTF-8 BOM. Each included file has its own offsets.
For `"\u{feff}Abcd"`, `A` occupies `3..4` and the end is 7. Byte 0 is a valid
selection boundary before the BOM but has no caret or IDE position. Bytes 1
and 2 are invalid.

`Layout::source` returns Typst's parsed `Source`, which omits one leading BOM.
`Jump::Source` offsets index **that source**, so use them directly for syntax
lookup. To move an editor selection or edit the original file, convert a jump
in the same checked layout. Package sources have no project offset.

```rust
use typst_session::{Jump, Layout, PagePoint};

fn project_hit(layout: Layout<'_>, point: PagePoint) -> Option<(String, usize)> {
    let Jump::Source { source, offset } = layout.jump_from_click(point)? else {
        return None;
    };
    let byte = layout.project_offset(source.id(), offset)?;
    Some((source.id().vpath().get_without_slash().to_owned(), byte))
}
```

For a textarea, convert UTF-16 against the original text. Inside `Driver::query`,
check `layout.world().project().file_bytes(&path)? == text.as_bytes()` before
using that byte for the caret and, on a miss, the first `positions_for_cursor`
baseline. Comparing the parsed text instead would reject a matching file with
a BOM. Keep the original bytes on open and save.

## Carets and selections (`geometry` feature)

For synchronous queries, replace the `typst-session` dependency above with:

```toml
[dependencies]
typst-session = { version = "0.11", features = ["geometry"] }
```

Add `"driver"` alongside `"geometry"` for scheduled queries.
The first geometry query builds a `GlyphIndex` for the displayed generation.
Rendering pages and following links do not build it. Clones of the returned
`Arc` share snapshot data; always check the displayed generation again for a
new interaction. The session reuses unresolved glyphs by `frame_hash` and
resolves spans against the compiled sources anew after every compilation.

```rust
# #[cfg(feature = "geometry")]
# {
use typst_session::{Caret, Generation, Rect, Session};

fn highlight(session: &Session, displayed: Generation, path: &str,
             start: usize, end: usize) -> Option<(Caret, Vec<Rect>)> {
    let layout = session.layout(displayed)?;
    let file = layout.source(path)?.id();
    let caret = layout.caret_for_cursor(path, end)?;
    let rects = layout.glyphs().selection(file, start..end);
    Some((caret, rects))
}
# use typst_session::typst_embed::{FontSet, Project, RenderEnvironment};
# let env = RenderEnvironment::builder()
#     .font_set(FontSet::from_font_files(typst_assets::fonts())).build()?;
# let mut s = Session::new(env.world(Project::from_source("Draft"))?);
# let token = s.compile().generation;
# let (caret, rects) = highlight(&s, token, "main.typ", 0, 5).unwrap();
# assert!(caret.exact && rects.len() == 1);
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

- Only project text leaves contribute stops. Offsets are UTF-8 bytes; invalid
  boundaries give `None` or an empty selection. Coordinates are image points
  including rendered bleed. Page numbers are zero-based occurrences, even for
  repeated images. A repeated source range can have several highlights but a
  caret returns just one position.
- `caret` and `caret_for_cursor` mark glyph anchors as `exact`, including
  byte-proportional interpolation inside a ligature. In markup gaps the
  preceding glyph gives an approximate caret; before the first there is none.
  `step` moves by glyph boundaries in source order. `vertical` and `line_bounds`
  need a direct anchor. Check the returned file before moving across includes.
- `offset_at` snaps to a stop even from whitespace. Use `jump_from_click` for
  actual targets, including generated text, package sources and links.
  `lines()` groups nearby baselines (0.5 pt tolerance) and orders stops by x.
  Selection merges whole glyphs starting in the range into one box per line.
  These are approximations for transformed text (unscaled font metrics),
  complex clusters, bidirectional text and multi-column layouts.
- Shaped byte lengths can differ from the source, e.g. `#lower[İabc]` or
  `#upper[ıabc]`. Stops stay within a text leaf on UTF-8 boundaries, but can
  overlap, cover neighboring characters or be missing. `exact` describes a
  glyph anchor, not a one-to-one mapping. Check the source model before
  applying page commands such as deletion.

With both features, use the same session through `Driver::query`:

```rust
# #[cfg(all(feature = "driver", feature = "geometry"))]
# {
use typst_session::{Caret, Driver, Generation};

async fn marker(driver: &Driver, displayed: Generation, path: String, byte: usize)
    -> Option<Caret>
{
    driver.query(displayed, move |layout| layout.caret_for_cursor(&path, byte))
        .await.flatten()
}
# }
```

Recheck the active project, displayed generation and cursor after awaiting.
If you need to distinguish a rejected query from a missing glyph caret, keep
the outer `Option` or try `positions_for_cursor` inside the same callback.

Geometry adapted from Mark Sagi-Kazar's `typst-editor` (`crates/engine/src/glyphs.rs`
and `layout.rs`, `a7382b1132572e774b4a526cae39b41ff8ec53ee`, MIT OR Apache-2.0).

## Scheduled previews (`driver` feature)

Enable `features = ["driver"]` on `typst-session` (Rust 1.92+,
Typst 0.15.1). No async runtime is required. Native builds use one session
thread. On `wasm32-unknown-unknown` the driver batches edits across browser input
events. It schedules compilation after 8 ms without an edit or 100 ms from the
start of the batch, whichever comes first. FIFO reads still run during the wait.
Browser timers can run late; compilation runs inline on the main thread.

```rust
# #[cfg(all(feature = "driver", not(target_arch = "wasm32")))]
# pollster::block_on(async {
use typst_session::{Driver, Session};
# use typst_session::typst_embed::{FontSet, Project, RenderEnvironment};
# let environment = RenderEnvironment::builder()
#     .font_set(FontSet::from_font_files(typst_assets::fonts())).build().unwrap();
# let project = Project::from_source("Draft");
let driver = Driver::new(Session::new(environment.world(project)?));
let mut view = driver.subscribe();
driver.update(|s| s.edit("main.typ", 0..0, "Hello ").unwrap())?;

while let Some(state) = view.next().await {
    // Display state.snapshot.pages, including stale pages during edits.
    if state.is_busy() { continue; }
    if let Some(token) = state.current_generation() {
        let points = driver.query(token, |layout| {
            layout.positions_for_cursor("main.typ", 1)
        }).await;
        // None means superseded or shut down.
        if let Some(points) = points { println!("{points:?}"); }
    }
    break;
}
# Ok::<(), Box<dyn std::error::Error>>(())
# }).unwrap();
```

Keep a handle at the project owner. Clone it for editing, and call `subscribe`
per viewer. Each subscription sees the current state and then only the latest
change; a slow viewer never queues old page sets. A precompiled session is
available immediately. Dropping a subscription does not stop work. Dropping
the last handle or calling `shutdown()` stops the driver and cancels pending
resolution. Synchronous work already running can finish; shutdown does not join it.

- `update` accepts a `Send + 'static` callback for input changes. Submit every
  edit in order; the driver drains queued changes before compiling. `Ok(())`
  means queued, not that the edit validated. Handle edit errors in the callback.
  Use `read` for FIFO input reads (e.g. cloning the project for saving).
- `requested` counts queued changes including retries. `pending` is set at
  submission, before the owner can apply them. Subscribers are notified once
  when a batch becomes pending. `driver.state().requested` reflects further
  submissions immediately. The enclosed `snapshot` describes the last publication.
  Use **`DriverState::is_stale()`** for display
  and **`current_generation()`** from the displayed state for interactions.
  `query` checks the token before dispatch, on the owner and at answer delivery.
  Return owned results; recheck the token after any further asynchronous work.
- `is_busy()` includes fetching. An idle failure still has diagnostics and may
  have stale images. Inspect `snapshot.missing_packages` even without a source.

### Package ownership

`Driver::new` acquires nothing. For live acquisition, use
`Driver::with_packages(session, Arc::new(source))` with a `PackageSource`,
for example `MemoryPackages` or a policy-gated source from `typst-package-source`.
Enable `browser` on that crate for `FetchPackageSource` on wasm, or `download`
for a native `SyncPackageSourceChain::universe(downloader)`. Native resolution
runs on separate threads with `pollster`; browser futures run as local tasks.
Use a closed world and one acquisition owner. For separate batch work use
`typst_embed::prepare_packages` with its synchronous preflight compiles.

Outstanding imports appear in `fetching`. Failures in `failures` are separate
from Typst's located diagnostics. They stay cached by exact spec across edits;
call `retry_package(spec)` to retry a still-missing import. Successful responses
enrich the base environment and trigger another compile to discover transitive
imports. `resolved` contains the acquired bundles for persistence. Preserve them
when changing inputs via `s.world().environment().to_builder()`; replacing the
entire environment replaces its packages too. Explicit overrides take precedence.
A removed import or manual replacement cancels an outstanding request; obsolete
responses cannot overwrite current contents.

## Related projects

- [`typst-embed`](https://docs.rs/typst-embed) builds the project world used by a session.
- [`diotypst`](https://docs.rs/diotypst) provides Dioxus views of a shared session
  with the `live` feature.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

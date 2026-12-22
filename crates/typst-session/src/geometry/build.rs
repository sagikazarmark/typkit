//! Frame walk and source indexing adapted from Mark Sagi-Kazar's typst-editor,
//! crates/engine/src/glyphs.rs at a7382b1132572e774b4a526cae39b41ff8ec53ee
//! (MIT OR Apache-2.0).

use super::{FileStops, GlyphIndex, Line, Stop};
use crate::Layout;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::ops::Range;
use std::sync::Arc;
use typst::layout::{Abs, Frame, FrameItem, Point, Transform};
use typst::syntax::{Span, SyntaxKind, SyntaxNode, VirtualRoot};

/// Only unresolved geometry can survive a compile. A session lends this cache
/// exclusively through its current layout, never with a caller-provided key.
#[derive(Default)]
pub(crate) struct Cache {
    frames: HashMap<u128, Vec<Glyph>>,
    index: Option<Arc<GlyphIndex>>,
}

impl Cache {
    pub(crate) fn invalidate(&mut self) {
        self.index = None;
    }

    pub(super) fn index(&mut self, layout: &Layout<'_>) -> Arc<GlyphIndex> {
        if let Some(index) = &self.index {
            return index.clone();
        }
        let mut previous = std::mem::take(&mut self.frames);
        let mut capacity = 0;
        for (page, image) in layout.document().pages().iter().zip(layout.pages()) {
            let glyphs = self.frames.entry(image.frame_hash).or_insert_with(|| {
                previous.remove(&image.frame_hash).unwrap_or_else(|| {
                    let origin = Transform::translate(
                        Abs::pt(image.origin_x_pt),
                        Abs::pt(image.origin_y_pt),
                    );
                    let mut glyphs = Vec::new();
                    walk(&page.frame, origin, &mut glyphs);
                    glyphs
                })
            });
            // Count every occurrence, even when two pages share a frame.
            capacity += glyphs.len();
        }
        drop(previous);
        let mut index = GlyphIndex {
            stops: Vec::with_capacity(capacity),
            ..Default::default()
        };
        let mut nodes = HashMap::new();
        for image in layout.pages() {
            index.resolve(
                layout,
                image.index,
                &self.frames[&image.frame_hash],
                &mut nodes,
            );
        }
        index.finish();
        let index = Arc::new(index);
        self.index = Some(index.clone());
        index
    }
}

struct Glyph {
    span: Span,
    span_offset: u16,
    len: usize,
    x0: f64,
    x1: f64,
    baseline: f64,
    ascent: f64,
    descent: f64,
}

fn walk(frame: &Frame, ts: Transform, glyphs: &mut Vec<Glyph>) {
    for (pos, item) in frame.items() {
        match item {
            FrameItem::Group(group) => {
                let ts = ts
                    .pre_concat(Transform::translate(pos.x, pos.y))
                    .pre_concat(group.transform);
                walk(&group.frame, ts, glyphs);
            }
            FrameItem::Text(text) => {
                let metrics = text.font.metrics();
                let ascent = metrics.ascender.at(text.size).to_pt();
                let descent = -metrics.descender.at(text.size).to_pt();
                let mut x = pos.x;
                for glyph in &text.glyphs {
                    let advance = glyph.x_advance.at(text.size);
                    let (span, span_offset) = glyph.span;
                    if let Some(id) = span.id()
                        && matches!(id.get().root(), VirtualRoot::Project)
                        && !glyph.range.is_empty()
                    {
                        let p0 = Point::new(x, pos.y).transform(ts);
                        let p1 = Point::new(x + advance, pos.y).transform(ts);
                        glyphs.push(Glyph {
                            span,
                            span_offset,
                            len: glyph.range().len(),
                            x0: p0.x.to_pt().min(p1.x.to_pt()),
                            x1: p0.x.to_pt().max(p1.x.to_pt()),
                            baseline: p0.y.to_pt(),
                            ascent,
                            descent,
                        });
                    }
                    x += advance;
                }
            }
            _ => {}
        }
    }
}

impl GlyphIndex {
    fn resolve(
        &mut self,
        layout: &Layout<'_>,
        page: usize,
        glyphs: &[Glyph],
        nodes: &mut HashMap<Span, Range<usize>>,
    ) {
        // Most glyphs in a word share a span. Resolve the leaf once per run.
        for run in glyphs.chunk_by(|a, b| a.span == b.span) {
            let span = run[0].span;
            let file = span.id().unwrap();
            let entry = match self.files.entry(file) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    let Some(parsed) = layout.project_source(file) else {
                        continue;
                    };
                    collect_text_nodes(parsed.source.root(), 0, nodes);
                    entry.insert(FileStops {
                        parsed,
                        by_src: Vec::new(),
                    })
                }
            };
            let Some(node) = nodes.get(&span) else {
                continue;
            };
            let leaf = &entry.parsed.source.text()[node.clone()];
            let base = entry.parsed.prefix + node.start;
            for g in run {
                // Shaped lengths can differ. Check both UTF-8 boundaries and
                // containment in the parsed leaf before shifting to file bytes.
                let offset = usize::from(g.span_offset);
                if leaf.get(offset..offset + g.len).is_none() {
                    continue;
                }
                let start = base + offset;
                self.stops.push(Stop {
                    page,
                    x0: g.x0,
                    x1: g.x1,
                    baseline: g.baseline,
                    ascent: g.ascent,
                    descent: g.descent,
                    file,
                    src: start..start + g.len,
                });
            }
        }
    }

    fn finish(&mut self) {
        // Extend by whole runs across pages: a single-file document needs
        // just one allocation for its source order.
        let mut start = 0;
        for run in self.stops.chunk_by(|a, b| a.file == b.file) {
            let file = self.files.get_mut(&run[0].file).unwrap();
            file.by_src.extend(start..start + run.len());
            start += run.len();
        }
        for file in self.files.values_mut() {
            file.by_src.sort_by_key(|&i| self.stops[i].src.start);
        }
        // A new page, baseline change or pen moving back left starts a line.
        self.line_of.reserve(self.stops.len());
        for run in self.stops.chunk_by(|last, stop| {
            last.page == stop.page
                && (last.baseline - stop.baseline).abs() < 0.5
                && stop.x0 >= last.x0 - 0.5
        }) {
            let start = self.line_of.len();
            self.line_of.resize(start + run.len(), self.lines.len());
            let mut line = Line {
                page: run[0].page,
                top: f64::INFINITY,
                bottom: f64::NEG_INFINITY,
                stops: (start..start + run.len()).collect(),
            };
            for stop in run {
                line.top = line.top.min(stop.baseline - stop.ascent);
                line.bottom = line.bottom.max(stop.baseline + stop.descent);
            }
            line.stops
                .sort_by(|&a, &b| self.stops[a].x0.total_cmp(&self.stops[b].x0));
            self.lines.push(line);
        }
    }
}

// One tree walk per file. Source::find scans siblings, so looking up each
// glyph independently can become quadratic on long documents.
fn collect_text_nodes(
    node: &SyntaxNode,
    mut offset: usize,
    nodes: &mut HashMap<Span, Range<usize>>,
) {
    if node.kind() == SyntaxKind::Text {
        nodes.insert(node.span(), offset..offset + node.len());
        return;
    }
    for child in node.children() {
        collect_text_nodes(child, offset, nodes);
        offset += child.len();
    }
}

#[cfg(test)]
#[test]
fn navigation_does_not_index_and_compilation_releases_resolved_geometry() {
    use crate::Session;
    use typst_embed::{FontSet, Project, RenderEnvironment};

    let env = RenderEnvironment::builder()
        .font_set(FontSet::from_font_files(typst_assets::fonts()))
        .build()
        .unwrap();
    let mut session = Session::new(env.world(Project::from_source("Word")).unwrap());
    let token = session.compile().generation;
    let layout = session.layout(token).unwrap();
    assert!(!layout.positions_for_cursor("main.typ", 1).is_empty());
    {
        let cache = session.geometry.lock().unwrap();
        assert!(cache.frames.is_empty() && cache.index.is_none());
    }

    let index = Arc::downgrade(&layout.glyphs());
    assert!(layout.caret_for_cursor("main.typ", 1).unwrap().exact);
    assert!(index.upgrade().is_some());
    session.compile();
    assert!(index.upgrade().is_none());
}

//! Frame walk and source indexing adapted from Mark Sagi-Kazar's typst-editor,
//! crates/engine/src/glyphs.rs at a7382b1132572e774b4a526cae39b41ff8ec53ee
//! (MIT OR Apache-2.0).

use super::{FileStops, GlyphIndex, Line, Stop};
use crate::Layout;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::ops::Range;
use std::sync::Arc;
use typst::World;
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
        let mut index = GlyphIndex::default();
        let mut nodes = HashMap::new();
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
            index.resolve(layout.world(), image.index, glyphs, &mut nodes);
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
        world: &dyn World,
        page: usize,
        glyphs: &[Glyph],
        nodes: &mut HashMap<Span, Range<usize>>,
    ) {
        self.stops.reserve(glyphs.len());
        for g in glyphs {
            let file = g.span.id().unwrap();
            let entry = match self.files.entry(file) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    let Ok(source) = world.source(file) else {
                        continue;
                    };
                    collect_text_nodes(source.root(), 0, nodes);
                    entry.insert(FileStops {
                        source,
                        by_src: Vec::new(),
                    })
                }
            };
            let Some(node) = nodes.get(&g.span) else {
                continue;
            };
            // Shaped text may have a different byte length from its source.
            // Never manufacture a stop outside the leaf or inside a code point.
            let offset = usize::from(g.span_offset);
            if offset + g.len > node.len() {
                continue;
            }
            let start = node.start + offset;
            let src = start..start + g.len;
            if entry.source.text().get(src.clone()).is_none() {
                continue;
            }
            entry.by_src.push(self.stops.len());
            self.stops.push(Stop {
                page,
                x0: g.x0,
                x1: g.x1,
                baseline: g.baseline,
                ascent: g.ascent,
                descent: g.descent,
                file,
                src,
            });
        }
    }

    fn finish(&mut self) {
        for file in self.files.values_mut() {
            file.by_src.sort_by_key(|&i| self.stops[i].src.start);
        }
        // A new page, baseline change or pen moving back left starts a line.
        self.line_of.reserve(self.stops.len());
        for (i, stop) in self.stops.iter().enumerate() {
            let continues = i > 0 && {
                let last = &self.stops[i - 1];
                last.page == stop.page
                    && (last.baseline - stop.baseline).abs() < 0.5
                    && stop.x0 >= last.x0 - 0.5
            };
            if !continues {
                self.lines.push(Line {
                    page: stop.page,
                    top: f64::INFINITY,
                    bottom: f64::NEG_INFINITY,
                    stops: Vec::new(),
                });
            }
            let line = self.lines.last_mut().unwrap();
            line.top = line.top.min(stop.baseline - stop.ascent);
            line.bottom = line.bottom.max(stop.baseline + stop.descent);
            line.stops.push(i);
            self.line_of.push(self.lines.len() - 1);
        }
        for line in &mut self.lines {
            line.stops
                .sort_by(|&a, &b| self.stops[a].x0.total_cmp(&self.stops[b].x0));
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

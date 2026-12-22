//! Adapted from Mark Sagi-Kazar's typst-editor, crates/engine/src/{glyphs,layout}.rs
//! at a7382b1132572e774b4a526cae39b41ff8ec53ee (MIT OR Apache-2.0).

mod build;

use crate::Layout;
use crate::navigation::ProjectSource;
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::sync::Arc;
use typst::syntax::FileId;

pub(super) use build::Cache;

impl Layout<'_> {
    /// Lazily index this generation's project text. The shared result is snapshot
    /// data: obtain a checked layout again before acting on a later interaction.
    pub fn glyphs(&self) -> Arc<GlyphIndex> {
        self.geometry.lock().unwrap().index(self)
    }

    /// Locate a UTF-8 byte boundary in a project file, counting any leading BOM.
    /// See [`GlyphIndex::caret`] for the preceding-glyph fallback.
    pub fn caret_for_cursor(&self, path: &str, offset: usize) -> Option<Caret> {
        let parsed = self.source_at(path)?;
        if !parsed.is_boundary(offset) {
            return None;
        }
        self.glyphs().caret(parsed.source.id(), offset)
    }
}

/// One glyph or ligature mapped to a project text leaf. Coordinates are in
/// image points; ascent and descent are distances from the baseline.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    /// Zero-based page occurrence.
    pub page: usize,
    pub x0: f64,
    pub x1: f64,
    pub baseline: f64,
    pub ascent: f64,
    pub descent: f64,
    pub file: FileId,
    /// Half-open UTF-8 byte range in the original project file, including
    /// any leading BOM in the byte count.
    pub src: Range<usize>,
}

/// Consecutive stops sharing an approximate baseline on one page occurrence.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub page: usize,
    pub top: f64,
    pub bottom: f64,
    /// Indices into [`GlyphIndex::stops`], sorted left to right.
    pub stops: Vec<usize>,
}

/// A caret in image points on a zero-based page occurrence.
#[derive(Clone, Debug, PartialEq)]
pub struct Caret {
    pub page: usize,
    pub x: f64,
    pub top: f64,
    pub bottom: f64,
    /// True for a direct glyph anchor, including interpolation inside a
    /// ligature. False for the preceding-glyph fallback.
    pub exact: bool,
}

/// A selection rectangle in image points on a zero-based page occurrence.
#[derive(Clone, Debug, PartialEq)]
pub struct Rect {
    pub page: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Project text in one compiled layout, obtained through [`Layout::glyphs`].
/// Offsets are UTF-8 byte boundaries in that generation's project files
/// ([`crate::Session::text`]), counting any leading BOM. Invalid queries
/// return `None` or no rectangles.
#[derive(Clone, Debug, Default)]
pub struct GlyphIndex {
    stops: Vec<Stop>,
    lines: Vec<Line>,
    line_of: Vec<usize>,
    files: HashMap<FileId, FileStops>,
}

#[derive(Clone, Debug)]
struct FileStops {
    parsed: ProjectSource,
    /// Stop indices in source order, preserving occurrences at the same byte.
    by_src: Vec<usize>,
}

impl GlyphIndex {
    /// Glyphs in frame traversal order, including repeated occurrences.
    pub fn stops(&self) -> &[Stop] {
        &self.stops
    }

    /// Visual lines in document order.
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    fn indices(&self, file: FileId, offset: usize) -> Option<&[usize]> {
        let file = self.files.get(&file)?;
        file.parsed.is_boundary(offset).then_some(&file.by_src)
    }

    /// Prefer a glyph starting here over the end of the preceding line.
    fn anchor(&self, file: FileId, offset: usize) -> Option<(usize, f64, bool)> {
        let indices = self.indices(file, offset)?;
        let i = indices.partition_point(|&s| self.stops[s].src.start < offset);
        if let Some(&s) = indices.get(i)
            && self.stops[s].src.start == offset
        {
            return Some((s, self.stops[s].x0, true));
        }
        let &s = indices[..i].last()?;
        let stop = &self.stops[s];
        if offset < stop.src.end {
            let t = (offset - stop.src.start) as f64 / stop.src.len() as f64;
            return Some((s, stop.x0 + t * (stop.x1 - stop.x0), true));
        }
        Some((s, stop.x1, offset == stop.src.end))
    }

    /// Locate a source boundary. In a gap (e.g. markup), use the preceding
    /// glyph's end with `exact = false`, or `None` before the first glyph.
    pub fn caret(&self, file: FileId, offset: usize) -> Option<Caret> {
        let (s, x, exact) = self.anchor(file, offset)?;
        let line = &self.lines[self.line_of[s]];
        Some(Caret {
            page: line.page,
            x,
            top: line.top,
            bottom: line.bottom,
            exact,
        })
    }

    /// Snap to a glyph boundary on the nearest line of this page, even in
    /// whitespace. Use [`Layout::jump_from_click`] for links and generated text.
    pub fn offset_at(&self, page: usize, x: f64, y: f64) -> Option<(FileId, usize)> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        let distance = |line: &Line| (line.top - y).max(y - line.bottom).max(0.0);
        let line = self
            .lines
            .iter()
            .filter(|l| l.page == page)
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))?;
        Some(self.offset_in_line(line, x))
    }

    fn offset_in_line(&self, line: &Line, x: f64) -> (FileId, usize) {
        for &s in &line.stops {
            let stop = &self.stops[s];
            if x < (stop.x0 + stop.x1) / 2.0 {
                return (stop.file, stop.src.start);
            }
        }
        let last = &self.stops[*line.stops.last().unwrap()];
        (last.file, last.src.end)
    }

    /// From a direct anchor, find the boundary at `goal_x` on the adjacent
    /// visual line. The returned file can differ across includes.
    pub fn vertical(
        &self,
        file: FileId,
        offset: usize,
        goal_x: f64,
        down: bool,
    ) -> Option<(FileId, usize)> {
        if !goal_x.is_finite() {
            return None;
        }
        let (s, _, true) = self.anchor(file, offset)? else {
            return None;
        };
        let line = self.line_of[s];
        let target = if down { line + 1 } else { line.checked_sub(1)? };
        Some(self.offset_in_line(self.lines.get(target)?, goal_x))
    }

    /// First and last boundaries in `file` on the directly anchored visual line.
    pub fn line_bounds(&self, file: FileId, offset: usize) -> Option<(usize, usize)> {
        let (s, _, true) = self.anchor(file, offset)? else {
            return None;
        };
        let mut stops = self.lines[self.line_of[s]]
            .stops
            .iter()
            .map(|&i| &self.stops[i])
            .filter(|s| s.file == file);
        let first = stops.next()?;
        Some((first.src.start, stops.next_back().unwrap_or(first).src.end))
    }

    /// Next or previous distinct glyph boundary in source order, skipping markup.
    pub fn step(&self, file: FileId, offset: usize, forward: bool) -> Option<usize> {
        let bounds = self
            .indices(file, offset)?
            .iter()
            .flat_map(|&i| [self.stops[i].src.start, self.stops[i].src.end]);
        if forward {
            bounds.filter(|&b| b > offset).min()
        } else {
            bounds.filter(|&b| b < offset).max()
        }
    }

    /// Highlight glyphs starting in a half-open source range, merging their
    /// extents into one rectangle per visual line in document order.
    pub fn selection(&self, file: FileId, range: Range<usize>) -> Vec<Rect> {
        let Some(file) = self.files.get(&file) else {
            return Vec::new();
        };
        if range.is_empty()
            || !file.parsed.is_boundary(range.start)
            || !file.parsed.is_boundary(range.end)
        {
            return Vec::new();
        }
        let mut rects = BTreeMap::<usize, Rect>::new();
        let first = file
            .by_src
            .partition_point(|&i| self.stops[i].src.start < range.start);
        for &s in &file.by_src[first..] {
            let stop = &self.stops[s];
            if stop.src.start >= range.end {
                break;
            }
            let line_index = self.line_of[s];
            let line = &self.lines[line_index];
            rects
                .entry(line_index)
                .and_modify(|rect| {
                    let x1 = (rect.x + rect.w).max(stop.x1);
                    rect.x = rect.x.min(stop.x0);
                    rect.w = x1 - rect.x;
                })
                .or_insert(Rect {
                    page: line.page,
                    x: stop.x0,
                    y: line.top,
                    w: stop.x1 - stop.x0,
                    h: line.bottom - line.top,
                });
        }
        rects.into_values().collect()
    }
}

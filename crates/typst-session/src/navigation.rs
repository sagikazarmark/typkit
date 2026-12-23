use crate::Layout;
use typst::World;
use typst::introspection::PagedPosition;
use typst::layout::{Abs, Frame, FrameItem, Point, Size};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::visualize::{Curve, CurveItem, FillRule, Geometry, Shape};
use typst_ide::Jump as IdeJump;

/// A point measured from the top left of an SVG image in typographic points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PagePoint {
    /// Zero-based page occurrence.
    pub page: usize,
    pub x: f64,
    pub y: f64,
}

/// The application chooses how to handle links, package sources and generated values.
#[derive(Clone, Debug)]
pub enum Jump {
    /// An exact incremental source and a UTF-8 byte offset within it.
    /// `source.id()` identifies the project file or package. Convert the parsed
    /// offset with [`Layout::project_offset`] before editing a project file.
    Source { source: Source, offset: usize },
    /// A generated run with no source span, e.g. a value from `sys.inputs`.
    Text(String),
    /// External link, not opened by the session.
    Url(String),
    /// Internal destination.
    Page(PagePoint),
}

/// Typst's file store strips one leading UTF-8 BOM when parsing. Keep the
/// displacement with the exact source, never with the reusable frame.
#[derive(Clone, Debug)]
pub(crate) struct ProjectSource {
    pub(crate) source: Source,
    pub(crate) prefix: usize,
}

impl ProjectSource {
    fn parsed_offset(&self, byte: usize) -> Option<usize> {
        let offset = byte.checked_sub(self.prefix)?;
        self.source
            .text()
            .is_char_boundary(offset)
            .then_some(offset)
    }

    #[cfg(feature = "geometry")]
    pub(crate) fn is_boundary(&self, byte: usize) -> bool {
        // A selection may start before the BOM even though it has no glyph.
        byte == 0 || self.parsed_offset(byte).is_some()
    }
}

impl Layout<'_> {
    /// Retrieve the actual parsed source for a project path, including an include.
    /// Its text omits one leading UTF-8 BOM, unlike [`crate::Session::text`].
    pub fn source(&self, path: &str) -> Option<Source> {
        Some(self.source_at(path)?.source)
    }

    pub(crate) fn source_at(&self, path: &str) -> Option<ProjectSource> {
        let path = VirtualPath::new(path).ok()?;
        // Avoid permanently interning arbitrary missing paths.
        let file = self.world.project().file(&path)?;
        let id = RootedPath::new(VirtualRoot::Project, path).intern();
        self.parsed_file(id, file.bytes())
    }

    pub(crate) fn project_source(&self, id: FileId) -> Option<ProjectSource> {
        if !matches!(id.get().root(), VirtualRoot::Project) {
            return None;
        }
        let file = self.world.project().file(id.vpath())?;
        self.parsed_file(id, file.bytes())
    }

    fn parsed_file(&self, id: FileId, bytes: &[u8]) -> Option<ProjectSource> {
        let source = self.world.source(id).ok()?;
        let bom = "\u{feff}".as_bytes();
        let prefix = if bytes.starts_with(bom) { bom.len() } else { 0 };
        (bytes.len() - prefix == source.text().len()).then_some(ProjectSource { source, prefix })
    }

    /// Convert a parsed byte boundary (e.g. from [`Jump::Source`]) to a byte
    /// boundary for [`crate::Session::edit`] in this generation. Returns `None`
    /// for package files, missing or invalid sources and invalid offsets.
    pub fn project_offset(&self, file: FileId, offset: usize) -> Option<usize> {
        let parsed = self.project_source(file)?;
        parsed
            .source
            .text()
            .is_char_boundary(offset)
            .then(|| parsed.prefix + offset)
    }

    /// Where the text containing a cursor appears, not individual caret geometry.
    /// Pass a UTF-8 byte boundary in the project file, counting any leading BOM.
    /// A cursor before the BOM has no parsed position.
    pub fn positions_for_cursor(&self, path: &str, offset: usize) -> Vec<PagePoint> {
        let Some(parsed) = self.source_at(path) else {
            return Vec::new();
        };
        let Some(offset) = parsed.parsed_offset(offset) else {
            return Vec::new();
        };
        typst_ide::jump_from_cursor(self.document, &parsed.source, offset)
            .into_iter()
            .filter_map(|pos| self.image_point(pos))
            .collect()
    }

    fn image_point(&self, position: PagedPosition) -> Option<PagePoint> {
        let page = position.page.get() - 1;
        let occurrence = self.pages.get(page)?;
        Some(PagePoint {
            page,
            x: position.point.x.to_pt() + occurrence.origin_x_pt,
            y: position.point.y.to_pt() + occurrence.origin_y_pt,
        })
    }

    /// Follow a link or locate a source or generated text run in this layout.
    pub fn jump_from_click(&self, at: PagePoint) -> Option<Jump> {
        let page = self.pages.get(at.page)?;
        if !(0.0..=page.image.width_pt).contains(&at.x)
            || !(0.0..=page.image.height_pt).contains(&at.y)
        {
            return None;
        }
        let position = PagedPosition {
            page: (at.page + 1).try_into().ok()?,
            point: Point::new(
                Abs::pt(at.x - page.origin_x_pt),
                Abs::pt(at.y - page.origin_y_pt),
            ),
        };
        let target = typst_ide::jump_from_click(self.world, self.document, &position);
        match target {
            Some(IdeJump::Url(url)) => Some(Jump::Url(url.to_string())),
            Some(IdeJump::Position(pos)) => self.image_point(pos).map(Jump::Page),
            // IDE skips detached glyphs and can return a shape behind the text.
            // Check for a generated run before accepting that source.
            _ => {
                let frame = &self.document.pages()[at.page].frame;
                if let Some(text) = generated_text(frame, position.point) {
                    return Some(Jump::Text(text.to_owned()));
                }
                let IdeJump::File(id, offset) = target? else {
                    return None;
                };
                let source = self.world.source(id).ok()?;
                source
                    .text()
                    .is_char_boundary(offset)
                    .then_some(Jump::Source { source, offset })
            }
        }
    }
}

// Follow typst-ide's stacking, clip and transform rules. A foreground hit
// must stop the search even when it occurs inside a nested group.
fn generated_text(frame: &Frame, click: Point) -> Option<&str> {
    enum Hit<'a> {
        Generated(&'a str),
        Other,
    }

    fn hit(frame: &Frame, click: Point) -> Option<Hit<'_>> {
        for &(mut pos, ref item) in frame.items().rev() {
            match item {
                FrameItem::Group(group) => {
                    let local = click - pos;
                    if group
                        .clip
                        .as_ref()
                        .is_some_and(|clip| !clip.contains(FillRule::NonZero, local))
                    {
                        continue;
                    }
                    if let Some(inverse) = group.transform.invert()
                        && let Some(target) = hit(&group.frame, local.transform_inf(inverse))
                    {
                        return Some(target);
                    }
                }
                FrameItem::Text(text) if (pos.y - text.size..=pos.y).contains(&click.y) => {
                    for glyph in &text.glyphs {
                        let width = glyph.x_advance.at(text.size);
                        if (pos.x..=pos.x + width).contains(&click.x) {
                            return Some(if glyph.span.0.id().is_none() {
                                Hit::Generated(&text.text)
                            } else {
                                Hit::Other
                            });
                        }
                        pos.x += width;
                    }
                }
                FrameItem::Image(_, size, _) if in_rect(click - pos, *size) => {
                    return Some(Hit::Other);
                }
                FrameItem::Shape(shape, _) if hits_shape(shape, click - pos) => {
                    return Some(Hit::Other);
                }
                _ => {}
            }
        }
        None
    }
    match hit(frame, click)? {
        Hit::Generated(text) if !text.trim().is_empty() => Some(text),
        _ => None,
    }
}

fn in_rect(point: Point, size: Size) -> bool {
    (Abs::zero()..=size.x).contains(&point.x) && (Abs::zero()..=size.y).contains(&point.y)
}

// Match the IDE's fill and stroke tests, not the shape's bounding box:
// text in the hollow center of an outline is still clickable.
fn hits_shape(shape: &Shape, point: Point) -> bool {
    if shape.fill.is_some()
        && match &shape.geometry {
            Geometry::Line(_) => false,
            Geometry::Rect(size) => in_rect(point, *size),
            Geometry::Curve(curve) => curve.contains(shape.fill_rule, point),
        }
    {
        return true;
    }
    let Some(stroke) = &shape.stroke else {
        return false;
    };
    if stroke.thickness.approx_empty() {
        return false;
    }
    let curve = match &shape.geometry {
        Geometry::Line(to) => &Curve(vec![CurveItem::Line(*to)]),
        Geometry::Rect(size) => &Curve::rect(*size),
        Geometry::Curve(curve) => curve,
    };
    curve.stroke_contains(stroke, point)
}

use super::{Jump, MAIN, PagePoint, SvgOptions, current, session};
use typst_embed::Project;

#[test]
fn unchanged_frames_use_shifted_include_offsets_and_distinct_occurrences() {
    let path = "part.typ";
    let text = "// note\n\nFirst.\n\n#pagebreak()\nSame\n#pagebreak()\nSame";
    let mut s = session("#include \"part.typ\"");
    s.set_file(path, text).unwrap();
    let first = s.compile();
    assert_eq!((first.pages, first.pages_rendered), (3, 2));
    let before = s.snapshot();
    let original = current(&s).glyphs();
    let file = current(&s).source(path).unwrap().id();
    let at = text.find("Same").unwrap();
    let start = original.caret(file, at).unwrap();
    assert!(start.exact);

    let extra = " more";
    s.edit(path, 7..7, extra).unwrap();
    assert!(s.layout(first.generation).is_none());
    let next = s.compile();
    assert_eq!(next.pages_rendered, 0);
    let layout = current(&s);
    let index = layout.glyphs();
    assert_eq!(layout.pages()[1].frame_hash, before.pages[1].frame_hash);
    assert_eq!(layout.pages()[1].image_hash, layout.pages()[2].image_hash);
    assert_ne!(layout.pages()[1].frame_hash, layout.pages()[2].frame_hash);
    for (page, old) in [(1, at), (2, text.rfind("Same").unwrap())] {
        let offset = old + extra.len();
        let caret = layout.caret_for_cursor(path, offset).unwrap();
        assert!(caret.exact);
        assert_eq!((caret.page, caret.x, caret.top), (page, start.x, start.top));
        let x = caret.x + 0.1;
        let y = (caret.top + caret.bottom) / 2.0;
        assert_eq!(index.offset_at(page, x, y), Some((file, offset)));
        let Some(Jump::Source {
            source,
            offset: hit,
        }) = layout.jump_from_click(PagePoint { page, x, y })
        else {
            panic!("expected an include hit")
        };
        assert_eq!((source.id(), hit), (file, offset));
        let rects = index.selection(file, offset..offset + 4);
        assert_eq!(rects.len(), 1);
        let rect = &rects[0];
        assert_eq!((rect.page, rect.x, rect.y), (page, caret.x, caret.top));
        assert_eq!(rect.h, caret.bottom - caret.top);
        assert!(rect.w > 0.0);
    }
    assert_eq!(original.caret(file, at), Some(start));
    assert!(!index.caret(file, at).unwrap().exact);
}

#[test]
fn lines_cross_includes_and_repeated_images_keep_every_selection() {
    let mut s = session("Start\n\n#include \"part.typ\"\n#pagebreak()\n#include \"part.typ\"");
    s.set_file("part.typ", "Again\n#pagebreak()\nEnd").unwrap();
    assert_eq!(s.compile().errors, 0);
    let layout = current(&s);
    let main = layout.source(MAIN).unwrap().id();
    let part = layout.source("part.typ").unwrap().id();
    let g = layout.glyphs();
    assert_eq!(layout.pages()[1].image_hash, layout.pages()[3].image_hash);
    assert_eq!(g.lines().len(), 5);
    assert_eq!(g.lines()[0].stops.len(), 5);
    assert_eq!(g.stops()[g.lines()[1].stops[0]].file, part);
    assert_eq!(g.line_bounds(main, 1), Some((0, 5)));
    assert_eq!(g.line_bounds(part, 1), Some((0, 5)));
    let x = g.caret(main, 0).unwrap().x;
    assert_eq!(g.vertical(main, 0, x, false), None);
    assert_eq!(g.vertical(main, 0, x, true), Some((part, 0)));
    assert_eq!(g.vertical(part, 0, x, false), Some((main, 0)));
    let rects = g.selection(part, 0..s.text("part.typ").unwrap().len());
    assert_eq!(
        rects.iter().map(|r| r.page).collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );
}

#[test]
fn expanded_text_cannot_split_a_source_character_or_escape_its_leaf() {
    // Uppercase ß produces two one-byte glyphs. Uppercase ΐ produces a
    // multi-codepoint cluster longer than the original two-byte text node.
    let text = "#upper[ß] #upper[ΐ] Plain";
    let mut s = session(text);
    assert_eq!(s.compile().errors, 0);
    let layout = current(&s);
    let g = layout.glyphs();
    assert_eq!(g.stops()[0].src.start, text.find("Plain").unwrap());
}

#[test]
fn unicode_ligatures_markup_and_invalid_queries() {
    let text = "// intro\né🙂 *office* #let x = 1";
    let mut s = session(text);
    assert_eq!(s.compile().errors, 0);
    let layout = current(&s);
    let file = layout.source(MAIN).unwrap().id();
    let g = layout.glyphs();
    let first = text.find('é').unwrap();
    let word = text.find("office").unwrap();
    assert_eq!(g.caret(file, 0), None);
    assert_eq!(g.step(file, first, true), Some(first + 2));
    assert_eq!(g.step(file, first + 2, true), Some(first + 6));
    assert_eq!(g.step(file, word, false), Some(word - 2));
    assert_eq!(g.step(file, word - 2, true), Some(word));
    let end = g.caret(file, word + 6).unwrap();
    let gap = g.caret(file, text.len()).unwrap();
    assert!(end.exact && !gap.exact);
    assert_eq!((gap.x, gap.top), (end.x, end.top));
    assert_eq!(g.line_bounds(file, text.len()), None);
    let ligature = g
        .stops()
        .iter()
        .find(|s| s.src.start > word && s.src.len() > 1)
        .unwrap();
    let inside = ligature.src.start + 1;
    let caret = layout.caret_for_cursor(MAIN, inside).unwrap();
    assert!(caret.exact && ligature.x0 < caret.x && caret.x < ligature.x1);
    assert_eq!(g.step(file, inside, true), Some(ligature.src.end));
    assert_eq!(g.step(file, inside, false), Some(ligature.src.start));
    for stop in g.stops() {
        assert!(text.get(stop.src.clone()).is_some());
    }
    for bad in [first + 1, first + 4, text.len() + 1, usize::MAX] {
        assert_eq!(layout.caret_for_cursor(MAIN, bad), None);
        assert_eq!(g.caret(file, bad), None);
        assert_eq!(g.line_bounds(file, bad), None);
        assert_eq!(g.step(file, bad, false), None);
        assert_eq!(g.step(file, bad, true), None);
        assert_eq!(g.vertical(file, bad, 0.0, true), None);
        assert!(g.selection(file, first..bad).is_empty());
        assert!(g.selection(file, bad..text.len()).is_empty());
    }
    assert!(g.selection(file, word..word).is_empty());
    assert_eq!(layout.caret_for_cursor("missing.typ", 0), None);
    assert_eq!(g.offset_at(usize::MAX, 0.0, 0.0), None);
    assert_eq!(g.offset_at(0, f64::NAN, 0.0), None);
    assert_eq!(g.offset_at(0, 0.0, f64::INFINITY), None);
    assert_eq!(g.vertical(file, word, f64::NEG_INFINITY, true), None);
}

#[test]
fn bleed_translates_nested_glyphs_once() {
    let text = "#set page(bleed: (left: 7pt, top: 5pt))\n#move(dx: 4pt, dy: 3pt)[Word]";
    let mut s = session(text);
    let at = text.find("Word").unwrap();
    assert_eq!(s.compile().errors, 0);
    let before = current(&s).caret_for_cursor(MAIN, at).unwrap();
    s.set_svg_options(SvgOptions {
        render_bleed: true,
        pretty: false,
    });
    s.compile();
    let layout = current(&s);
    let after = layout.caret_for_cursor(MAIN, at).unwrap();
    assert!((after.x - before.x - 7.0).abs() < 1e-6);
    assert!((after.top - before.top - 5.0).abs() < 1e-6);
    let click = PagePoint {
        page: 0,
        x: after.x + 0.1,
        y: (after.top + after.bottom) / 2.0,
    };
    assert!(
        matches!(layout.jump_from_click(click), Some(Jump::Source { offset, .. }) if offset == at)
    );
}

#[test]
fn dirty_failed_and_replaced_sessions_cannot_reuse_old_answers() {
    let mut s = session("Word");
    let first = s.compile().generation;
    let caret = current(&s).caret_for_cursor(MAIN, 0).unwrap();
    let mut other = session("// note\nWord");
    let token = other.compile().generation;
    assert_eq!(first.number(), token.number());
    assert!(other.layout(first).is_none() && s.layout(token).is_none());
    assert_eq!(current(&other).caret_for_cursor(MAIN, 0), None);
    s.set_file(MAIN, "#oops").unwrap();
    assert!(s.layout(first).is_none());
    let failed = s.compile();
    assert_eq!(failed.errors, 1);
    assert!(s.snapshot().is_stale());
    assert!(s.layout(first).is_none() && s.layout(failed.generation).is_none());
    s.replace_project(Project::from_source("// note\nWord"))
        .unwrap();
    assert_eq!(s.compile().pages_rendered, 0);
    assert!(s.layout(first).is_none());
    assert_eq!(current(&s).caret_for_cursor(MAIN, 0), None);
    assert_eq!(current(&s).caret_for_cursor(MAIN, 8), Some(caret));
}

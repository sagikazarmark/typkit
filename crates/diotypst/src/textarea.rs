//! Convert between raw UTF-8 source bytes and textarea UTF-16 selection offsets.
//!
//! Pass the original project text in both directions, including any leading
//! BOM. A textarea displays CRLF and lone CR as one LF. Offsets past the end
//! clamp to the end of the result. Glyph and cursor queries use these project
//! bytes directly. Convert a parsed source jump with
//! [`typst_session::Layout::project_offset`] before calling [`utf16_index`].
//! These conversions need no DOM and work on native targets too.

// Adapted from Mark Sagi-Kazar's typst-editor, crates/dioxus/src/text.rs
// at a7382b1132572e774b4a526cae39b41ff8ec53ee (MIT OR Apache-2.0).

/// The byte offset in `text` for a textarea's `selectionStart` or `selectionEnd`.
/// An offset inside a surrogate pair rounds forward to the end of the character.
pub fn byte_index(text: &str, utf16: usize) -> usize {
    let mut units = 0;
    for (byte, c) in textarea_chars(text) {
        if units >= utf16 {
            return byte;
        }
        units += c.len_utf16();
    }
    text.len()
}

/// The textarea selection offset for a byte offset in `text`.
/// A byte inside a UTF-8 character rounds down to its start. The boundary
/// between CR and LF maps to the position after the displayed newline.
pub fn utf16_index(text: &str, byte: usize) -> usize {
    let byte = text.floor_char_boundary(byte);
    textarea_chars(text)
        .take_while(|(i, _)| *i < byte)
        .map(|(_, c)| c.len_utf16())
        .sum()
}

// Retain the source byte index of each displayed character.
fn textarea_chars(text: &str) -> impl Iterator<Item = (usize, char)> {
    text.char_indices().filter_map(|(i, c)| match c {
        '\n' if text[..i].ends_with('\r') => None,
        '\r' => Some((i, '\n')),
        _ => Some((i, c)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displayed_boundaries_round_trip_across_mixed_endings_and_combining_marks() {
        let text = "😀\r\ne\u{301}\r尾\n";
        for (byte, utf16) in [
            (0, 0),
            (4, 2),
            (6, 3),
            (7, 4),
            (9, 5),
            (10, 6),
            (13, 7),
            (14, 8),
        ] {
            assert_eq!(utf16_index(text, byte), utf16);
            assert_eq!(byte_index(text, utf16), byte);
        }
    }

    #[test]
    fn split_characters_and_crlf_have_one_canonical_boundary() {
        let text = "a😀\r\nb";
        assert_eq!(byte_index(text, 2), 5);
        for byte in 2..5 {
            assert_eq!(utf16_index(text, byte), 1);
        }
        assert_eq!(utf16_index(text, 6), 4);
        assert_eq!(byte_index(text, 4), 7);
    }

    #[test]
    fn offsets_clamp_to_the_end_in_the_target_units() {
        for (text, units) in [("", 0), ("é😀\r\n", 4), ("\r\r\n\n", 3)] {
            assert_eq!(byte_index(text, usize::MAX), text.len());
            assert_eq!(utf16_index(text, usize::MAX), units);
        }
    }
}

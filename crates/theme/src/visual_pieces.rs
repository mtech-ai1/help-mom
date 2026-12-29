use std::ops::Range;

use unicode_bidi::{BidiInfo, ParagraphInfo};

use crate::has_right_to_left_text::has_right_to_left_text;

/// A stretch of a line that egui writes in one direction.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct VisualPiece {
    pub(crate) text: String,
    /// Whether the shaper writes it from right to left, in the font of the
    /// right-to-left text.
    pub(crate) is_right_to_left: bool,
}

/// The line `line_range` of `paragraph`, cut into the pieces that egui lays
/// out one after the other from left to right to show the line as it reads,
/// as the Unicode bidirectional algorithm orders its runs.
///
/// egui's shaper takes each stretch of one font as a run, and writes a run
/// from right to left by itself when its first letter is a right-to-left
/// one. So a right-to-left run stays whole and in the order it is read, to be
/// written in the font of the right-to-left text, which the text beside it
/// is not in; one without a letter, which the shaper would write from left to
/// right, is turned here.
pub(crate) fn visual_pieces(
    bidi_info: &BidiInfo<'_>,
    paragraph: &ParagraphInfo,
    line_range: Range<usize>,
) -> Vec<VisualPiece> {
    if line_range.is_empty() {
        return Vec::new();
    }
    let (levels, level_runs) = bidi_info.visual_runs(paragraph, line_range);
    level_runs
        .into_iter()
        .map(|level_run| {
            let is_right_to_left = levels[level_run.start].is_rtl();
            let run_text = &bidi_info.text[level_run];
            let text = if is_right_to_left && !has_right_to_left_text(run_text) {
                mirrored(run_text)
            } else {
                run_text.to_string()
            };
            VisualPiece { text, is_right_to_left }
        })
        .collect()
}

/// A right-to-left run without a letter, as it is seen: its characters last
/// to first, and its brackets turned.
fn mirrored(run_text: &str) -> String {
    run_text
        .chars()
        .rev()
        .map(|character| match character {
            '(' => ')',
            ')' => '(',
            '[' => ']',
            ']' => '[',
            '{' => '}',
            '}' => '{',
            '<' => '>',
            '>' => '<',
            other_character => other_character,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pieces of the one line of `text`, each with whether it is written
    /// from right to left.
    fn visual_pieces_of(text: &str) -> Vec<(String, bool)> {
        let bidi_info = BidiInfo::new(text, None);
        visual_pieces(&bidi_info, &bidi_info.paragraphs[0], 0..text.len())
            .into_iter()
            .map(|visual_piece| (visual_piece.text, visual_piece.is_right_to_left))
            .collect()
    }

    #[test]
    fn a_hebrew_line_is_one_right_to_left_piece_in_the_order_it_is_read() {
        // Exercise
        let pieces = visual_pieces_of("לחצו על הכפתור");

        // Verify
        assert_eq!(pieces, [("לחצו על הכפתור".to_string(), true)]);
    }

    #[test]
    fn a_latin_name_in_a_hebrew_line_is_a_left_to_right_piece_between_the_hebrew_after_it_and_before_it() {
        // Exercise
        let pieces = visual_pieces_of("פתחו את Google Chrome עכשיו");

        // Verify
        assert_eq!(
            pieces,
            [(" עכשיו".to_string(), true), ("Google Chrome".to_string(), false), ("פתחו את ".to_string(), true)]
        );
    }

    #[test]
    fn a_number_in_a_hebrew_line_keeps_its_digits_in_order() {
        // Exercise
        let pieces = visual_pieces_of("עמוד 12 מתוך");

        // Verify
        assert_eq!(pieces, [(" מתוך".to_string(), true), ("12".to_string(), false), ("עמוד ".to_string(), true)]);
    }

    #[test]
    fn a_line_without_right_to_left_text_is_one_left_to_right_piece() {
        // Exercise
        let pieces = visual_pieces_of("Press F12 to start");

        // Verify
        assert_eq!(pieces, [("Press F12 to start".to_string(), false)]);
    }

    #[test]
    fn a_hebrew_word_in_a_latin_line_stays_where_it_is_read() {
        // Exercise
        let pieces = visual_pieces_of("Call דנה now");

        // Verify
        assert_eq!(pieces, [("Call ".to_string(), false), ("דנה".to_string(), true), (" now".to_string(), false)]);
    }

    #[test]
    fn the_bracket_after_a_latin_name_that_ends_a_hebrew_line_is_turned_to_close_it_on_its_left() {
        // Exercise
        let pieces = visual_pieces_of("הדפדפן (Chrome)");

        // Verify
        assert_eq!(pieces, [("(".to_string(), true), ("Chrome".to_string(), false), ("הדפדפן (".to_string(), true)]);
    }

    #[test]
    fn an_empty_line_has_no_pieces() {
        // Setup SUT
        let bidi_info = BidiInfo::new("שלום", None);

        // Exercise
        let pieces = visual_pieces(&bidi_info, &bidi_info.paragraphs[0], 0..0);

        // Verify
        assert!(pieces.is_empty());
    }
}

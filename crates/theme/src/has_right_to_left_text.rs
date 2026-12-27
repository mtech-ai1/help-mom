use unicode_bidi::{BidiClass, bidi_class};

/// Whether `text` has a letter of a script written from right to left, such
/// as Hebrew's, which egui alone would lay out in the wrong order.
pub(crate) fn has_right_to_left_text(text: &str) -> bool {
    text.chars().any(|character| matches!(bidi_class(character), BidiClass::R | BidiClass::AL))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_with_a_hebrew_word_has_right_to_left_text() {
        // Exercise and verify
        assert!(has_right_to_left_text("Open שלום"));
    }

    #[test]
    fn a_text_of_latin_letters_digits_and_punctuation_has_no_right_to_left_text() {
        // Exercise and verify
        assert!(!has_right_to_left_text("Press F12, then click (1)."));
    }
}

use std::ops::Range;

use eframe::egui::Context;
use eframe::egui::text::{LayoutJob, TextFormat};

use crate::Typeface;
use crate::has_right_to_left_text::has_right_to_left_text;

/// Where each line of the paragraph `paragraph_range` of `text` starts and
/// ends, so that no line of whole words written in `text_format` is wider
/// than `wrap_width`: at least one line, which is empty for an empty
/// paragraph. A word wider than `wrap_width` has a line of its own, which it
/// overflows.
pub(crate) fn line_ranges(
    context: &Context,
    text: &str,
    paragraph_range: Range<usize>,
    text_format: &TextFormat,
    wrap_width: f32,
) -> Vec<Range<usize>> {
    if !wrap_width.is_finite() {
        return vec![paragraph_range];
    }
    // The wider of the space between two words in the text's font and in the
    // font of its right-to-left text, so that a line is never wider than
    // counted here.
    let right_to_left_font_id = Typeface::right_to_left(&text_format.font_id);
    let space_width = context.fonts_mut(|fonts| {
        fonts.glyph_width(&text_format.font_id, ' ').max(fonts.glyph_width(&right_to_left_font_id, ' '))
    });
    let mut line_ranges = Vec::new();
    let mut line: Option<(Range<usize>, f32)> = None;
    let mut word_start = paragraph_range.start;
    for word in text[paragraph_range.clone()].split(' ') {
        let word_range = word_start..word_start + word.len();
        word_start = word_range.end + 1;
        if word.is_empty() {
            continue;
        }
        let word_width = width_of(context, word, text_format);
        line = Some(match line {
            None => (word_range, word_width),
            Some((line_range, line_width)) => {
                let spaces_width = (word_range.start - line_range.end) as f32 * space_width;
                let widened_line_width = line_width + spaces_width + word_width;
                if widened_line_width <= wrap_width {
                    (line_range.start..word_range.end, widened_line_width)
                } else {
                    line_ranges.push(line_range);
                    (word_range, word_width)
                }
            }
        });
    }
    line_ranges.push(line.map_or(paragraph_range.start..paragraph_range.start, |(line_range, _)| line_range));
    line_ranges
}

/// How wide `word` is in `text_format`, on one line: in the font of the
/// right-to-left text when it has a right-to-left letter.
fn width_of(context: &Context, word: &str, text_format: &TextFormat) -> f32 {
    let mut word_format = text_format.clone();
    if has_right_to_left_text(word) {
        word_format.font_id = Typeface::right_to_left(&text_format.font_id);
    }
    let layout_job = LayoutJob::single_section(word.to_string(), word_format);
    context.fonts_mut(|fonts| fonts.layout_job(layout_job)).size().x
}

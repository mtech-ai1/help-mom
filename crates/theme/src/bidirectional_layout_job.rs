use std::ops::Range;

use eframe::egui::Context;
use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use unicode_bidi::{BidiInfo, Level, ParagraphInfo};

use crate::LayoutDirection;
use crate::Typeface;
use crate::has_right_to_left_text::has_right_to_left_text;
use crate::line_ranges::line_ranges;
use crate::visual_pieces::{VisualPiece, visual_pieces};

/// Under the last line of a text cut at its last allowed line.
const ELLIPSIS: &str = "…";

/// The layout of `text` in `text_format`, wrapped at `wrap_width` in at most
/// `max_rows` lines, the rest elided, which every text that may be in the
/// user's language goes through.
///
/// A text without a right-to-left letter is laid out by egui as ever. egui
/// lays text out from left to right only, so for any other text this breaks
/// the lines itself and gives egui each line as the pieces it is seen in, the
/// right-to-left ones in the font of the right-to-left text. The lines of a
/// right-to-left paragraph end together, at the end of the widest line: the
/// galley is as wide as its widest line and keeps its origin at its top-left
/// corner, as a left-to-right one, and whoever paints it places it.
pub fn bidirectional_layout_job(
    context: &Context,
    text: &str,
    text_format: TextFormat,
    wrap_width: f32,
    max_rows: usize,
) -> LayoutJob {
    if !has_right_to_left_text(text) {
        let mut layout_job = LayoutJob::single_section(text.to_string(), text_format);
        layout_job.wrap = TextWrapping { max_width: wrap_width, max_rows, ..TextWrapping::default() };
        return layout_job;
    }
    // In a window that runs from right to left, a text with right-to-left
    // letters is a right-to-left paragraph even when it starts with a Latin
    // name, as the guidance model's answers about a program often do.
    let base_level = LayoutDirection::of(context).is_right_to_left().then(Level::rtl);
    let bidi_info = BidiInfo::new(text, base_level);
    let mut lines: Vec<(&ParagraphInfo, Range<usize>)> = Vec::new();
    for paragraph in &bidi_info.paragraphs {
        let paragraph_text = text[paragraph.range.clone()].trim_end_matches(['\n', '\r']);
        let paragraph_range = paragraph.range.start..paragraph.range.start + paragraph_text.len();
        for line_range in line_ranges(context, text, paragraph_range, &text_format, wrap_width) {
            lines.push((paragraph, line_range));
        }
    }
    let is_elided = lines.len() > max_rows;
    lines.truncate(max_rows);

    let line_count = lines.len();
    let mut laid_out_lines = Vec::with_capacity(line_count);
    for (line_index, (paragraph, line_range)) in lines.into_iter().enumerate() {
        let is_right_to_left = paragraph.level.is_rtl();
        let mut pieces = visual_pieces(&bidi_info, paragraph, line_range);
        if is_elided && line_index + 1 == line_count {
            // After the line's last word, which a right-to-left line shows
            // on its left.
            let ellipsis_index = if is_right_to_left { 0 } else { pieces.len() };
            pieces.insert(ellipsis_index, VisualPiece { text: ELLIPSIS.to_string(), is_right_to_left: false });
        }
        let width = width_of(context, &pieces, &text_format);
        laid_out_lines.push((pieces, is_right_to_left, width));
    }
    let widest_line_width = laid_out_lines.iter().map(|(_, _, width)| *width).fold(0.0, f32::max);

    let mut layout_job = LayoutJob::default();
    for (line_index, (pieces, is_right_to_left, width)) in laid_out_lines.into_iter().enumerate() {
        let mut leading_space = if is_right_to_left { widest_line_width - width } else { 0.0 };
        for piece in &pieces {
            layout_job.append(&piece.text, leading_space, format_of(piece, &text_format));
            leading_space = 0.0;
        }
        if line_index + 1 < line_count {
            layout_job.append("\n", 0.0, text_format.clone());
        }
    }
    layout_job
}

/// `text_format` for `piece`: in the font of the right-to-left text for a
/// right-to-left piece.
fn format_of(piece: &VisualPiece, text_format: &TextFormat) -> TextFormat {
    let mut piece_format = text_format.clone();
    if piece.is_right_to_left {
        piece_format.font_id = Typeface::right_to_left(&text_format.font_id);
    }
    piece_format
}

/// How wide `pieces` are in `text_format`, one after the other on one line.
fn width_of(context: &Context, pieces: &[VisualPiece], text_format: &TextFormat) -> f32 {
    let mut layout_job = LayoutJob::default();
    for piece in pieces {
        layout_job.append(&piece.text, 0.0, format_of(piece, text_format));
    }
    context.fonts_mut(|fonts| fonts.layout_job(layout_job)).size().x
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Color32, FontId};

    use super::*;
    use crate::Typeface;

    #[test]
    fn the_lines_of_a_wrapped_hebrew_paragraph_end_at_the_same_right_edge() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);

        // Exercise
        let mut right_edges = Vec::new();
        context
            .run_ui(Default::default(), |ui| {
                let text_format = TextFormat::simple(FontId::proportional(20.0), Color32::WHITE);
                let text = "פתחו את Google Chrome ולחצו על הכפתור הכחול שבראש העמוד";
                let layout_job = bidirectional_layout_job(ui.ctx(), text, text_format, 200.0, usize::MAX);
                let galley = ui.painter().layout_job(layout_job);
                right_edges = galley.rows.iter().map(|placed_row| placed_row.rect().max.x.round()).collect();
            })
            .drop_without_applying_deltas();

        // Verify
        assert!(right_edges.len() > 1);
        assert!(right_edges.iter().all(|right_edge| *right_edge == right_edges[0]));
    }

    #[test]
    fn a_hebrew_text_longer_than_its_allowed_lines_keeps_only_those_lines() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);

        // Exercise
        let mut line_count = 0;
        context
            .run_ui(Default::default(), |ui| {
                let text_format = TextFormat::simple(FontId::proportional(20.0), Color32::WHITE);
                let text = "פתחו את Google Chrome ולחצו על הכפתור הכחול שבראש העמוד";
                let layout_job = bidirectional_layout_job(ui.ctx(), text, text_format, 200.0, 2);
                line_count = ui.painter().layout_job(layout_job).rows.len();
            })
            .drop_without_applying_deltas();

        // Verify
        assert_eq!(line_count, 2);
    }

    #[test]
    fn a_hebrew_sentence_that_starts_with_a_latin_name_ends_with_that_name_in_a_right_to_left_window() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);
        LayoutDirection::RightToLeft.install(&context);

        // Exercise
        let text_format = TextFormat::simple(FontId::proportional(20.0), Color32::WHITE);
        let layout_job = bidirectional_layout_job(&context, "Chrome פתוח", text_format, f32::INFINITY, usize::MAX);

        // Verify: the Hebrew piece, which the shaper writes from right to
        // left, its space first, is left of the name.
        assert_eq!(layout_job.text, " פתוחChrome");
    }
}

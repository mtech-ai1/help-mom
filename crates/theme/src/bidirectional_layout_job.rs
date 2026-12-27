use std::ops::Range;

use eframe::egui::Context;
use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use unicode_bidi::{BidiInfo, ParagraphInfo};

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
/// the lines itself, gives egui each line as the pieces it is seen in, the
/// right-to-left ones in the font of the right-to-left text, and starts the
/// lines of a right-to-left paragraph so that they end at `wrap_width`: the
/// galley keeps its origin at its top-left corner, and whoever paints it
/// places it as a left-to-right one.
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
    let bidi_info = BidiInfo::new(text, None);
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

    let mut layout_job = LayoutJob::default();
    let line_count = lines.len();
    for (line_index, (paragraph, line_range)) in lines.into_iter().enumerate() {
        let is_last_line = line_index + 1 == line_count;
        let is_right_to_left = paragraph.level.is_rtl();
        let mut pieces = visual_pieces(&bidi_info, paragraph, line_range);
        if is_elided && is_last_line {
            // After the line's last word, which a right-to-left line shows
            // on its left.
            let ellipsis_index = if is_right_to_left { 0 } else { pieces.len() };
            pieces.insert(ellipsis_index, VisualPiece { text: ELLIPSIS.to_string(), is_right_to_left: false });
        }
        let mut leading_space = if is_right_to_left && wrap_width.is_finite() {
            (wrap_width - width_of(context, &pieces, &text_format)).max(0.0)
        } else {
            0.0
        };
        for piece in &pieces {
            layout_job.append(&piece.text, leading_space, format_of(piece, &text_format));
            leading_space = 0.0;
        }
        if !is_last_line {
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

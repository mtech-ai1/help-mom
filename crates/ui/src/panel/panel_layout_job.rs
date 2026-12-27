use std::sync::Arc;

use cyrano_theme::{Typeface, bidirectional_layout_job};
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, Context, FontId, Galley, Painter};

/// `text` wrapped at `wrap_width`, in the type scale's line height for its
/// size, as the panel lays it out: also before the panel is painted, to know
/// its height.
pub(crate) fn layout_panel_text(
    painter: &Painter,
    text: &str,
    font_id: FontId,
    colour: Color32,
    wrap_width: f32,
) -> Arc<Galley> {
    painter.layout_job(panel_layout_job(painter.ctx(), text, font_id, colour, wrap_width, usize::MAX))
}

/// `text` on one line, however long, as the panel writes a label.
pub(crate) fn layout_panel_label(painter: &Painter, text: &str, font_id: FontId, colour: Color32) -> Arc<Galley> {
    let text_format = TextFormat::simple(font_id, colour);
    painter.layout_job(bidirectional_layout_job(painter.ctx(), text, text_format, f32::INFINITY, usize::MAX))
}

/// The layout of [`layout_panel_text`], in at most `max_rows` lines, the rest
/// elided.
pub(crate) fn panel_layout_job(
    context: &Context,
    text: &str,
    font_id: FontId,
    colour: Color32,
    wrap_width: f32,
    max_rows: usize,
) -> LayoutJob {
    let line_height = Some(Typeface::line_height(font_id.size));
    let text_format = TextFormat { font_id, color: colour, line_height, ..TextFormat::default() };
    bidirectional_layout_job(context, text, text_format, wrap_width, max_rows)
}

use std::sync::Arc;

use eframe::egui::{Color32, FontId, Galley, Painter};

use crate::widgets::text_layout::text_layout_job::text_layout_job;

/// `text` in `font_id` and `colour`, wrapped at `wrap_width`, infinite for a
/// text on one line, for a widget that paints it itself.
pub(crate) fn text_galley(
    painter: &Painter,
    text: &str,
    font_id: FontId,
    colour: Color32,
    wrap_width: f32,
) -> Arc<Galley> {
    painter.layout_job(text_layout_job(painter.ctx(), text, font_id, colour, wrap_width))
}

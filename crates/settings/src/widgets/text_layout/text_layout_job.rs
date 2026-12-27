use cyrano_theme::bidirectional_layout_job;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, Context, FontId};

/// The layout of `text` in `font_id` and `colour`, wrapped at `wrap_width`,
/// infinite for a text on one line: for a widget of egui's that takes a
/// layout, or to change the layout before it becomes a galley.
/// `Color32::PLACEHOLDER` leaves the colour to the widget.
pub(crate) fn text_layout_job(
    context: &Context,
    text: &str,
    font_id: FontId,
    colour: Color32,
    wrap_width: f32,
) -> LayoutJob {
    bidirectional_layout_job(context, text, TextFormat::simple(font_id, colour), wrap_width, usize::MAX)
}

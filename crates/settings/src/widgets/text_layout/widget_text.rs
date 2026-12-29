use cyrano_theme::bidirectional_layout_job;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, FontId, TextStyle, Ui};

/// The layout of `text` in `font_id` and `colour`, wrapped at `wrap_width`,
/// infinite for a text on one line, for a widget of egui's added to `ui`,
/// which takes a layout where it takes a text. `Color32::PLACEHOLDER` leaves
/// the colour to the widget.
pub(crate) fn widget_layout_job(ui: &Ui, text: &str, font_id: FontId, colour: Color32, wrap_width: f32) -> LayoutJob {
    // As egui sets a widget's text in its line, which moves it by a pixel at
    // some sizes.
    let text_format = TextFormat { valign: ui.text_valign(), ..TextFormat::simple(font_id, colour) };
    bidirectional_layout_job(ui.ctx(), text, text_format, wrap_width, usize::MAX)
}

/// `text` on one line for a widget of egui's that writes it in the style's
/// button font and in its own colour, which follows the pointer: a menu's
/// item, or a combo box's chosen value.
pub(crate) fn widget_text(ui: &Ui, text: &str) -> LayoutJob {
    widget_layout_job(ui, text, TextStyle::Button.resolve(ui.style()), Color32::PLACEHOLDER, f32::INFINITY)
}

/// `text` on one line as the hint of a text field written in `font_id`, in
/// the colour of egui's hints: a field colours only a hint that it lays out
/// itself.
pub(crate) fn hint_text(ui: &Ui, text: &str, font_id: &FontId) -> LayoutJob {
    widget_layout_job(ui, text, font_id.clone(), ui.visuals().weak_text_color(), f32::INFINITY)
}

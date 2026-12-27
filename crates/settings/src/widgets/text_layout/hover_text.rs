use cyrano_theme::has_right_to_left_text;
use eframe::egui::{Color32, Label, Response, TextStyle};

use crate::widgets::text_layout::widget_text::widget_layout_job;

/// `response`, which shows `text` when the pointer rests on its widget, as
/// `Response::on_hover_text` does.
pub(crate) fn hover_text(response: Response, text: &str) -> Response {
    response.on_hover_ui(|ui| {
        let font_id = TextStyle::Body.resolve(ui.style());
        // A tooltip is as wide as its text. The bidirectional layout breaks
        // a text into lines that are a little narrower than the width it is
        // given, so in the width the tooltip took it would break it again,
        // into more lines, at every frame: a right-to-left text is broken
        // once, at the widest a tooltip may be.
        let tooltip_width = ui.spacing().tooltip_width;
        let layout_job = widget_layout_job(ui, text, font_id, Color32::PLACEHOLDER, tooltip_width);
        if has_right_to_left_text(text) {
            ui.add(Label::new(layout_job).extend());
        } else {
            ui.add(Label::new(layout_job).wrap());
        }
    })
}

use cyrano_theme::{Typeface, YELLOW, bidirectional_layout_job};
use eframe::egui::text::TextFormat;
use eframe::egui::{Hyperlink, Response, Stroke, Ui};

use crate::settings_theme::BODY_SIZE;

/// A link to `url`, labelled `label` on one line, underlined, in yellow.
pub(crate) fn link(ui: &mut Ui, label: &str, url: &str) -> Response {
    let text_format = TextFormat {
        underline: Stroke::new(1.0, YELLOW),
        valign: ui.text_valign(),
        ..TextFormat::simple(Typeface::regular(BODY_SIZE), YELLOW)
    };
    let layout_job = bidirectional_layout_job(ui.ctx(), label, text_format, f32::INFINITY, usize::MAX);
    ui.add(Hyperlink::from_label_and_url(layout_job, url))
}

use cyrano_theme::{OUTLINE, Typeface};
use eframe::egui::Ui;

use crate::settings_theme::BODY_SIZE;
use crate::widgets::text_layout::text_label;

/// A sentence that explains a field, in the quieter grey.
pub(crate) fn note(ui: &mut Ui, text: impl Into<String>) {
    text_label(ui, &text.into(), Typeface::regular(BODY_SIZE), OUTLINE);
}

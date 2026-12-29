use eframe::egui::Ui;

use crate::settings_theme::{SETTINGS_FIELD_LOOK, SETTINGS_FORM_LOOK};
use crate::text::TextFieldMenuText;
use crate::widgets::{FieldStart, form_row, hint_text, single_line_edit, single_line_writing, text_field_with_menu};

/// The row of a model's field, labelled `label`, which shows `default_model`
/// while it is blank.
pub(crate) fn model_row(
    ui: &mut Ui,
    label: &str,
    model: &mut Option<String>,
    default_model: &str,
    text_field_menu_text: &TextFieldMenuText,
) {
    form_row(ui, &SETTINGS_FORM_LOOK, label, |ui| {
        let text_field_writing = single_line_writing(ui, &SETTINGS_FIELD_LOOK, FieldStart::Left, false);
        let hint = hint_text(ui, default_model, &text_field_writing.font_id);
        text_field_with_menu(
            ui,
            model.get_or_insert_default(),
            |ui, text| single_line_edit(ui, text, &SETTINGS_FIELD_LOOK).hint_text(hint),
            &text_field_writing,
            text_field_menu_text,
        );
    });
    // The file leaves out a blank model, which is the default.
    if model.as_deref().is_some_and(|model| model.trim().is_empty()) {
        *model = None;
    }
}

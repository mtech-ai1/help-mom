use eframe::egui::{ComboBox, Ui};

use crate::widgets::direction::{WidgetMirror, mirror_painted_shapes, next_shape};
use crate::widgets::menu_items::menu_items;
use crate::widgets::text_layout::widget_text;

/// One of a closed set of values. `None` means the default, which `all`
/// lists like any other value. Choosing the value of `saved_value` again
/// restores `saved_value` itself, `None` included, so that the form has no
/// change to save and the file keeps following the default. The window's
/// style makes it a field's height, with a field's corners. Its text is
/// where the window's lines start, and its arrow where they end.
pub(crate) fn choice_field<Choice: Copy + Default + PartialEq>(
    ui: &mut Ui,
    id_salt: &str,
    value: &mut Option<Choice>,
    saved_value: Option<Choice>,
    all: &[Choice],
    name: impl Fn(Choice) -> String,
) {
    let current_choice = value.unwrap_or_default();
    let selected_text = widget_text(ui, &name(current_choice));
    let first_shape = next_shape(ui);
    let combo_box =
        ComboBox::from_id_salt(id_salt).selected_text(selected_text).width(ui.available_width()).show_ui(ui, |ui| {
            menu_items(ui, |ui| {
                for choice in all {
                    let choice_name = widget_text(ui, &name(*choice));
                    if ui.selectable_label(*choice == current_choice, choice_name).clicked() {
                        *value = if *choice == saved_value.unwrap_or_default() { saved_value } else { Some(*choice) };
                    }
                }
            });
        });
    // egui's combo box has its text at its left and its arrow at its right
    // in any layout. Its menu is painted in a layer of its own, and stays.
    mirror_painted_shapes(ui, first_shape, WidgetMirror::of(ui, combo_box.response.rect));
}

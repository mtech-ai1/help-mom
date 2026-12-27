use eframe::egui::{CornerRadius, Stroke, Ui};

use crate::widgets::direction::directed_layout;

/// Adds `add_items` to a menu, of a combo box or of a text field, packed
/// tighter than the form, as its items are a list, not fields, each item's
/// text still when hovered, and starting where the window's lines start.
pub(crate) fn menu_items<R>(ui: &mut Ui, add_items: impl FnOnce(&mut Ui) -> R) -> R {
    let spacing = ui.spacing_mut();
    spacing.item_spacing.y = 2.0;
    spacing.interact_size.y = 40.0;
    let widgets = &mut ui.visuals_mut().widgets;
    // egui draws a menu item at rest without its outline but still takes
    // the outline's width off its margin, so the item would move when
    // hovered. Without an outline at rest, its text stays where it is.
    widgets.inactive.bg_stroke = Stroke::NONE;
    for widget_visuals in [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active] {
        widget_visuals.corner_radius = CornerRadius::same(8);
    }
    let menu_layout = directed_layout(ui, *ui.layout());
    ui.with_layout(menu_layout, add_items).inner
}

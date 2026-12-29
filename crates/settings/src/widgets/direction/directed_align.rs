use cyrano_theme::LayoutDirection;
use eframe::egui::{Align, Align2, Ui};

/// `align`, written for a window that runs from left to right, as the
/// window of `ui` runs: what was at the left is at the right when its layout
/// direction is right to left.
pub(crate) fn directed_align(ui: &Ui, align: Align2) -> Align2 {
    let [horizontal_align, vertical_align] = align.0;
    let directed_horizontal_align = match (LayoutDirection::of(ui.ctx()), horizontal_align) {
        (LayoutDirection::LeftToRight, _) | (LayoutDirection::RightToLeft, Align::Center) => horizontal_align,
        (LayoutDirection::RightToLeft, Align::Min) => Align::Max,
        (LayoutDirection::RightToLeft, Align::Max) => Align::Min,
    };
    Align2([directed_horizontal_align, vertical_align])
}

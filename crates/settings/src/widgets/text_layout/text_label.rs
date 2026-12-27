use cyrano_theme::{bidirectional_layout_job, has_right_to_left_text};
use eframe::egui::text::TextFormat;
use eframe::egui::{Color32, FontId, Label, Response, Ui};

use crate::widgets::text_layout::hover_text::hover_text;
use crate::widgets::text_layout::text_galley::text_galley;
use crate::widgets::text_layout::widget_text::widget_layout_job;

/// `text` in `font_id` and `colour`, wrapped across the width that `ui` has
/// left, and aligned as the layout of `ui` aligns its lines: for a `ui` of a
/// width of its own, not one that takes its width from what it holds, as a
/// tooltip, where [`hover_text`] writes.
pub(crate) fn text_label(ui: &mut Ui, text: &str, font_id: FontId, colour: Color32) -> Response {
    let layout_job = widget_layout_job(ui, text, font_id, colour, ui.available_width());
    ui.add(Label::new(layout_job).wrap())
}

/// `text` in `font_id` and `colour` on one line, cut short with an ellipsis
/// where the width that `ui` has left ends, with its whole text under the
/// pointer then.
pub(crate) fn one_line_label(ui: &mut Ui, text: &str, font_id: FontId, colour: Color32) -> Response {
    let available_width = ui.available_width();
    let text_format = TextFormat { valign: ui.text_valign(), ..TextFormat::simple(font_id.clone(), colour) };
    let layout_job = bidirectional_layout_job(ui.ctx(), text, text_format, available_width, 1);
    // egui shows a cut label's text under the pointer as it lays it out
    // itself, a right-to-left text with its words in the wrong order: such a
    // text is shown here instead.
    let has_right_to_left_text = has_right_to_left_text(text);
    let response = ui.add(Label::new(layout_job).truncate().show_tooltip_when_elided(!has_right_to_left_text));
    let is_cut = has_right_to_left_text
        && text_galley(ui.painter(), text, font_id.clone(), colour, f32::INFINITY).size().x > available_width;
    if is_cut { hover_text(response, text) } else { response }
}

#[cfg(test)]
mod tests {
    use cyrano_theme::{LayoutDirection, Typeface};
    use eframe::egui::{Align, Context, Layout, Rect, UiBuilder, pos2};

    use super::*;
    use crate::widgets::direction::directed_layout;

    /// Where a label of `text` is, alone in a column that starts at the
    /// left as the canvas draws it, from 100 to 500 across, in a window of
    /// `layout_direction`.
    fn label_rect_in_a_column(layout_direction: LayoutDirection, text: &str) -> Rect {
        let context = Context::default();
        Typeface::install(&context);
        layout_direction.install(&context);
        let column_rect = Rect::from_min_max(pos2(100.0, 0.0), pos2(500.0, 300.0));
        let mut label_rect = Rect::NOTHING;
        context
            .run_ui(Default::default(), |ui| {
                let column_layout = directed_layout(ui, Layout::top_down(Align::Min));
                ui.scope_builder(UiBuilder::new().max_rect(column_rect).layout(column_layout), |ui| {
                    label_rect = text_label(ui, text, Typeface::regular(17.0), Color32::WHITE).rect;
                });
            })
            .drop_without_applying_deltas();
        label_rect
    }

    #[test]
    fn a_label_in_a_right_to_left_window_ends_at_its_columns_right_edge() {
        // Exercise
        let label_rect = label_rect_in_a_column(LayoutDirection::RightToLeft, "שלום");

        // Verify
        assert_eq!(label_rect.right(), 500.0);
    }

    #[test]
    fn a_label_in_a_left_to_right_window_starts_at_its_columns_left_edge() {
        // Exercise
        let label_rect = label_rect_in_a_column(LayoutDirection::LeftToRight, "Hello");

        // Verify
        assert_eq!(label_rect.left(), 100.0);
    }
}

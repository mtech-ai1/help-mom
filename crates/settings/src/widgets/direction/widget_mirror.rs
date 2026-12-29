use std::sync::Arc;

use cyrano_theme::LayoutDirection;
use eframe::egui::{Color32, Galley, Painter, Pos2, Rect, Ui, pos2};

/// Where a widget that paints itself puts each of its parts. The widget
/// places them from left to right, as the canvas draws it, and paints each
/// where this says: there, or, in a window that runs from right to left, on
/// the other side of the widget's middle. A part moves and keeps its own
/// shape: a tick is never turned, and a text reads as it is laid out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WidgetMirror {
    /// The widget's vertical middle, in a window that runs from right to
    /// left.
    axis_x: Option<f32>,
}

impl WidgetMirror {
    /// Of the widget that takes `widget_rect` in the window of `ui`.
    pub(crate) fn of(ui: &Ui, widget_rect: Rect) -> WidgetMirror {
        WidgetMirror::in_direction(LayoutDirection::of(ui.ctx()), widget_rect)
    }

    fn in_direction(layout_direction: LayoutDirection, widget_rect: Rect) -> WidgetMirror {
        match layout_direction {
            LayoutDirection::LeftToRight => WidgetMirror { axis_x: None },
            LayoutDirection::RightToLeft => WidgetMirror { axis_x: Some(widget_rect.center().x) },
        }
    }

    pub(crate) fn is_mirrored(self) -> bool {
        self.axis_x.is_some()
    }

    pub(crate) fn x(self, x: f32) -> f32 {
        self.axis_x.map_or(x, |axis_x| 2.0 * axis_x - x)
    }

    pub(crate) fn position(self, position: Pos2) -> Pos2 {
        pos2(self.x(position.x), position.y)
    }

    pub(crate) fn rect(self, rect: Rect) -> Rect {
        match self.axis_x {
            None => rect,
            Some(_) => Rect::from_min_max(pos2(self.x(rect.max.x), rect.min.y), pos2(self.x(rect.min.x), rect.max.y)),
        }
    }

    /// Paints `galley`, laid out from its top-left corner, where a widget
    /// placed that corner at `top_left`.
    pub(crate) fn paint_galley(self, painter: &Painter, top_left: Pos2, galley: Arc<Galley>, colour: Color32) {
        let placed_rect = self.rect(Rect::from_min_size(top_left, galley.size()));
        painter.galley(placed_rect.min, galley, colour);
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::vec2;

    use super::*;

    #[test]
    fn a_part_at_the_left_of_a_widget_goes_to_its_right_in_a_right_to_left_window() {
        // Setup SUT
        let widget_rect = Rect::from_min_size(pos2(100.0, 20.0), vec2(200.0, 40.0));
        let widget_mirror = WidgetMirror::in_direction(LayoutDirection::RightToLeft, widget_rect);

        // Exercise
        let placed_rect = widget_mirror.rect(Rect::from_min_size(pos2(110.0, 30.0), vec2(20.0, 20.0)));

        // Verify
        assert_eq!(placed_rect, Rect::from_min_size(pos2(270.0, 30.0), vec2(20.0, 20.0)));
    }

    #[test]
    fn a_part_stays_where_it_is_placed_in_a_left_to_right_window() {
        // Setup SUT
        let widget_rect = Rect::from_min_size(pos2(100.0, 20.0), vec2(200.0, 40.0));
        let widget_mirror = WidgetMirror::in_direction(LayoutDirection::LeftToRight, widget_rect);

        // Exercise
        let placed_rect = widget_mirror.rect(Rect::from_min_size(pos2(110.0, 30.0), vec2(20.0, 20.0)));

        // Verify
        assert_eq!(placed_rect, Rect::from_min_size(pos2(110.0, 30.0), vec2(20.0, 20.0)));
    }
}

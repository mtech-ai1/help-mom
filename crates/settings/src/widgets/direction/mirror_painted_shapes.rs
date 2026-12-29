use eframe::egui::layers::ShapeIdx;
use eframe::egui::{Shape, Ui};

use crate::widgets::direction::widget_mirror::WidgetMirror;

/// The next shape that `ui` paints, from which [`mirror_painted_shapes`]
/// mirrors.
pub(crate) fn next_shape(ui: &Ui) -> ShapeIdx {
    let layer_id = ui.layer_id();
    ui.ctx().graphics_mut(|graphics| graphics.entry(layer_id).next_idx())
}

/// Moves the texts and the outlines that `ui` painted since `first_shape`
/// where `widget_mirror` puts them: for a widget of egui's own that places
/// its parts from left to right whatever its layout, as a combo box places
/// its text and its arrow, and that takes the pointer anywhere on it, so
/// that moving what it painted moves nothing that it senses. A widget of the
/// window's own places its parts through [`WidgetMirror`] instead.
pub(crate) fn mirror_painted_shapes(ui: &Ui, first_shape: ShapeIdx, widget_mirror: WidgetMirror) {
    if !widget_mirror.is_mirrored() {
        return;
    }
    let layer_id = ui.layer_id();
    ui.ctx().graphics_mut(|graphics| {
        let paint_list = graphics.entry(layer_id);
        for shape_index in first_shape.0..paint_list.next_idx().0 {
            paint_list.mutate_shape(ShapeIdx(shape_index), |clipped_shape| {
                mirror_shape(&mut clipped_shape.shape, widget_mirror);
            });
        }
    });
}

#[expect(clippy::wildcard_enum_match_arm, reason = "egui's shapes, of which a combo box paints these")]
fn mirror_shape(shape: &mut Shape, widget_mirror: WidgetMirror) {
    match shape {
        Shape::Vec(shapes) => {
            for shape in shapes {
                mirror_shape(shape, widget_mirror);
            }
        }
        Shape::Rect(rect_shape) => rect_shape.rect = widget_mirror.rect(rect_shape.rect),
        Shape::Path(path_shape) => {
            for point in &mut path_shape.points {
                *point = widget_mirror.position(*point);
            }
            // A closed path keeps the way it winds, which its fill goes by.
            if path_shape.closed {
                path_shape.points.reverse();
            }
        }
        // The galley's own box moves, with its lines as they are in it.
        Shape::Text(text_shape) => {
            let galley_rect = text_shape.galley.rect.translate(text_shape.pos.to_vec2());
            text_shape.pos.x += widget_mirror.rect(galley_rect).min.x - galley_rect.min.x;
        }
        _ => {}
    }
}

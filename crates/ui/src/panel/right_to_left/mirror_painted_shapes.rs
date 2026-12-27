use std::sync::Arc;

use eframe::egui::layers::ShapeIdx;
use eframe::egui::{CornerRadius, Pos2, Rect, Shape, Ui, pos2, vec2};

/// The next shape that `ui` paints, from which [`mirror_painted_shapes`]
/// mirrors.
pub(crate) fn next_shape(ui: &Ui) -> ShapeIdx {
    let layer_id = ui.layer_id();
    ui.ctx().graphics_mut(|graphics| graphics.entry(layer_id).next_idx())
}

/// Mirrors about the vertical line at `axis_x` everything that `ui` painted
/// since `first_shape`: how the panel runs from right to left. The panel is
/// painted as the canvas draws it, from left to right, and then turned as a
/// whole, as a toolkit mirrors a window for a right-to-left language, so that
/// no painter places anything twice. What is drawn turns with it, as the
/// arrows must; a text and a photo move to the other side and stay as they
/// are. Whoever takes clicks on what it painted takes them in
/// [`mirrored_rect`] of where it painted.
pub(crate) fn mirror_painted_shapes(ui: &Ui, first_shape: ShapeIdx, axis_x: f32) {
    let layer_id = ui.layer_id();
    ui.ctx().graphics_mut(|graphics| {
        let paint_list = graphics.entry(layer_id);
        for shape_index in first_shape.0..paint_list.next_idx().0 {
            paint_list.mutate_shape(ShapeIdx(shape_index), |clipped_shape| {
                if clipped_shape.clip_rect.is_finite() {
                    clipped_shape.clip_rect = mirrored_rect(clipped_shape.clip_rect, axis_x);
                }
                mirror_shape(&mut clipped_shape.shape, axis_x);
            });
        }
    });
}

/// `rect` on the other side of the vertical line at `axis_x`.
pub(crate) fn mirrored_rect(rect: Rect, axis_x: f32) -> Rect {
    Rect::from_min_max(pos2(2.0 * axis_x - rect.max.x, rect.min.y), pos2(2.0 * axis_x - rect.min.x, rect.max.y))
}

fn mirrored_position(position: Pos2, axis_x: f32) -> Pos2 {
    pos2(2.0 * axis_x - position.x, position.y)
}

fn mirror_shape(shape: &mut Shape, axis_x: f32) {
    match shape {
        Shape::Vec(shapes) => {
            for shape in shapes {
                mirror_shape(shape, axis_x);
            }
        }
        Shape::Circle(circle_shape) => circle_shape.center = mirrored_position(circle_shape.center, axis_x),
        Shape::Ellipse(ellipse_shape) => ellipse_shape.center = mirrored_position(ellipse_shape.center, axis_x),
        Shape::LineSegment { points, .. } => {
            for point in points {
                *point = mirrored_position(*point, axis_x);
            }
        }
        Shape::Path(path_shape) => {
            for point in &mut path_shape.points {
                *point = mirrored_position(*point, axis_x);
            }
            // A closed path keeps the way it winds, which its fill goes by.
            if path_shape.closed {
                path_shape.points.reverse();
            }
        }
        Shape::Rect(rect_shape) => {
            rect_shape.rect = mirrored_rect(rect_shape.rect, axis_x);
            let CornerRadius { nw, ne, sw, se } = rect_shape.corner_radius;
            rect_shape.corner_radius = CornerRadius { nw: ne, ne: nw, sw: se, se: sw };
        }
        Shape::QuadraticBezier(bezier_shape) => {
            for point in &mut bezier_shape.points {
                *point = mirrored_position(*point, axis_x);
            }
        }
        Shape::CubicBezier(bezier_shape) => {
            for point in &mut bezier_shape.points {
                *point = mirrored_position(*point, axis_x);
            }
        }
        // The galley's own box moves, with its lines as they are in it.
        Shape::Text(text_shape) => {
            let galley_rect = text_shape.galley.rect;
            text_shape.pos.x = 2.0 * axis_x - text_shape.pos.x - galley_rect.min.x - galley_rect.max.x;
        }
        // An image moves and is not turned.
        Shape::Mesh(mesh) => {
            let bounds = mesh.calc_bounds();
            let moved = mirrored_rect(bounds, axis_x).min.x - bounds.min.x;
            Arc::make_mut(mesh).translate(vec2(moved, 0.0));
        }
        // The panel paints none of these.
        Shape::Noop | Shape::Band(_) | Shape::Callback(_) | Shape::Clear(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Color32, Stroke};

    use super::*;

    #[test]
    fn a_rect_mirrors_to_the_same_distance_on_the_other_side_of_the_axis() {
        // Exercise
        let mirrored = mirrored_rect(Rect::from_min_max(pos2(10.0, 5.0), pos2(40.0, 25.0)), 100.0);

        // Verify
        assert_eq!(mirrored, Rect::from_min_max(pos2(160.0, 5.0), pos2(190.0, 25.0)));
    }

    #[test]
    fn a_mirrored_line_starts_and_ends_on_the_other_side_of_the_axis() {
        // Setup SUT
        let mut shape = Shape::line_segment([pos2(10.0, 0.0), pos2(30.0, 8.0)], Stroke::new(1.0, Color32::WHITE));

        // Exercise
        mirror_shape(&mut shape, 100.0);

        // Verify
        let Shape::LineSegment { points, .. } = shape else { panic!("the shape is still a line segment") };
        assert_eq!(points, [pos2(190.0, 0.0), pos2(170.0, 8.0)]);
    }

    #[test]
    fn a_mirrored_rect_shape_swaps_its_left_corners_radii_with_its_right_ones() {
        // Setup SUT
        let rect = Rect::from_min_max(pos2(10.0, 0.0), pos2(30.0, 8.0));
        let mut shape = Shape::rect_filled(rect, CornerRadius { nw: 1, ne: 2, sw: 3, se: 4 }, Color32::WHITE);

        // Exercise
        mirror_shape(&mut shape, 100.0);

        // Verify
        let Shape::Rect(rect_shape) = shape else { panic!("the shape is still a rect") };
        assert_eq!(rect_shape.corner_radius, CornerRadius { nw: 2, ne: 1, sw: 4, se: 3 });
    }
}

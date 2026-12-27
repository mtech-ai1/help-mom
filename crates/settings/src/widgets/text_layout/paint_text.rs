use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect};

use crate::widgets::text_layout::text_galley::text_galley;

/// Paints `text` on one line in `font_id` and `colour`, with its `anchor` at
/// `position`, as `Painter::text` does, and returns where.
pub(crate) fn paint_text(
    painter: &Painter,
    position: Pos2,
    anchor: Align2,
    text: &str,
    font_id: FontId,
    colour: Color32,
) -> Rect {
    let galley = text_galley(painter, text, font_id, colour, f32::INFINITY);
    let rect = anchor.anchor_size(position, galley.size());
    painter.galley(rect.min, galley, colour);
    rect
}

use cyrano_theme::{INK, RAISED, SECONDARY_TEXT, TEXT, Typeface, YELLOW};
use eframe::egui::{CornerRadius, CursorIcon, Role, Sense, Ui, WidgetInfo, pos2, vec2};

use crate::settings_theme::{BODY_SIZE, CONTROL_HEIGHT};
use crate::widgets::direction::WidgetMirror;
use crate::widgets::focus_ring::focus_ring;
use crate::widgets::text_layout::text_galley;

const TRACK_WIDTH: f32 = 48.0;
const TRACK_HEIGHT: f32 = 28.0;
const KNOB_DIAMETER: f32 = 22.0;
const LABEL_GAP: f32 = 12.0;

/// A switch and its label, on a line as tall as a field: yellow with an ink
/// knob at the right when on, grey with a light one at the left when off, and
/// the other way round in a window that runs from right to left.
/// Clicking either flips `on`. Returns whether it changed.
pub(crate) fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> bool {
    let galley = text_galley(ui.painter(), label, Typeface::regular(BODY_SIZE), TEXT, f32::INFINITY);
    let size = vec2(TRACK_WIDTH + LABEL_GAP + galley.size().x, CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, *on, label));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.clicked() {
        *on = !*on;
    }
    let track = eframe::egui::Rect::from_min_size(
        pos2(rect.left(), rect.center().y - TRACK_HEIGHT / 2.0),
        vec2(TRACK_WIDTH, TRACK_HEIGHT),
    );
    let (track_fill, knob_fill, knob_x) = if *on {
        (YELLOW, INK, track.right() - TRACK_HEIGHT / 2.0)
    } else {
        (RAISED, SECONDARY_TEXT, track.left() + TRACK_HEIGHT / 2.0)
    };
    let label_top_left = pos2(track.right() + LABEL_GAP, rect.center().y - galley.size().y / 2.0);
    let widget_mirror = WidgetMirror::of(ui, rect);
    let track = widget_mirror.rect(track);
    let painter = ui.painter();
    painter.rect_filled(track, CornerRadius::same((TRACK_HEIGHT / 2.0) as u8), track_fill);
    if response.has_focus() {
        focus_ring(painter, track, (TRACK_HEIGHT / 2.0) as u8);
    }
    painter.circle_filled(pos2(widget_mirror.x(knob_x), track.center().y), KNOB_DIAMETER / 2.0, knob_fill);
    widget_mirror.paint_galley(painter, label_top_left, galley, TEXT);
    response.clicked()
}

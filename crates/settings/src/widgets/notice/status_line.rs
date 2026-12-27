use std::f32::consts::TAU;

use cyrano_theme::{GREEN, LayoutDirection, RAISED, RED, SECONDARY_TEXT, Typeface, YELLOW};
use eframe::egui::{Color32, Painter, Pos2, Sense, Shape, Stroke, Ui, Vec2};

use crate::settings_theme::BODY_SIZE;
use crate::widgets::line_icon::LineIcon;
use crate::widgets::text_layout::{one_line_label, text_label};

/// The tone of a notice, which its colour and icon say, so that it is not
/// read from the colour alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StatusTone {
    Success,
    Failure,
    /// Something under way: in yellow, with the spinner as its icon.
    Pending,
    /// A plain fact, in the secondary text's grey.
    Info,
    /// Something waiting for the user, in yellow.
    Attention,
}

const ICON_SIZE: f32 = 20.0;
const ICON_GAP: f32 = 8.0;
/// The spinner's ring, and one turn of its yellow quarter, in seconds.
const SPINNER_RING_WIDTH: f32 = 3.0;
const SPINNER_TURN: f32 = 0.9;

/// The design system's status line, under the field or button it concerns:
/// the tone's ring icon, or the spinner, and bold text, in the tone's
/// colour. In a layout from the end of the window's lines, it still reads
/// from its own start: its icon is before its text.
pub(crate) fn status_line(ui: &mut Ui, tone: StatusTone, text: &str) {
    paint_status_line(ui, tone, text, false);
}

/// The status line under a name in a row, on one line, so that it stays
/// inside the row: cut short with an ellipsis where it does not fit, with
/// its whole text under the pointer.
pub(crate) fn row_status_line(ui: &mut Ui, tone: StatusTone, text: &str) {
    paint_status_line(ui, tone, text, true);
}

fn paint_status_line(ui: &mut Ui, tone: StatusTone, text: &str, on_one_line: bool) {
    // As tall as its text, not as a control: a row is at least as tall as
    // the interaction size of the ui it starts in.
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = ICON_SIZE;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = ICON_GAP;
            let colour = tone_colour(tone);
            let mark = |ui: &mut Ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(ICON_SIZE), Sense::hover());
                let ring_icon = match tone {
                    StatusTone::Success => LineIcon::TickRing,
                    StatusTone::Failure => LineIcon::CrossRing,
                    StatusTone::Info => LineIcon::InfoRing,
                    StatusTone::Attention => LineIcon::AttentionRing,
                    StatusTone::Pending => {
                        paint_spinner(ui.painter(), rect.center(), ui.input(|input| input.time));
                        ui.ctx().request_repaint();
                        return;
                    }
                };
                ring_icon.paint(ui.painter(), rect, colour, 2.4);
            };
            let label = |ui: &mut Ui| {
                if on_one_line {
                    one_line_label(ui, text, Typeface::bold(BODY_SIZE), colour);
                } else {
                    text_label(ui, text, Typeface::bold(BODY_SIZE), colour);
                }
            };
            // The row runs against the window's lines in a layout that
            // starts from their end, as the save bar's: what is added first
            // is then last.
            let window_runs_right_to_left = LayoutDirection::of(ui.ctx()).is_right_to_left();
            if ui.layout().prefer_right_to_left() != window_runs_right_to_left {
                label(ui);
                mark(ui);
            } else {
                mark(ui);
                label(ui);
            }
        });
    });
}

/// The colour of `tone`'s text and icon.
pub(crate) fn tone_colour(tone: StatusTone) -> Color32 {
    match tone {
        StatusTone::Success => GREEN,
        StatusTone::Failure => RED,
        StatusTone::Pending | StatusTone::Attention => YELLOW,
        StatusTone::Info => SECONDARY_TEXT,
    }
}

/// The design system's spinner, centred on `centre` at `time`: a raised
/// ring with a yellow quarter, which turns once in 0.9 seconds.
fn paint_spinner(painter: &Painter, centre: Pos2, time: f64) {
    let radius = (ICON_SIZE - SPINNER_RING_WIDTH) / 2.0;
    painter.circle_stroke(centre, radius, Stroke::new(SPINNER_RING_WIDTH, RAISED));
    // Wraps every hour, so that the seconds stay precise as f32.
    let start = TAU * ((time % 3600.0) as f32 / SPINNER_TURN) - TAU / 4.0;
    let quarter: Vec<Pos2> = (0..=12)
        .map(|index| {
            let angle = start + TAU / 4.0 * index as f32 / 12.0;
            centre + radius * Vec2::angled(angle)
        })
        .collect();
    painter.add(Shape::line(quarter, Stroke::new(SPINNER_RING_WIDTH, YELLOW)));
}

use cyrano_theme::{RAISED, SURFACE, TEXT, Typeface, bidirectional_layout_job};
use eframe::egui::{CornerRadius, Response, Sense, Stroke, StrokeKind, TextFormat, Ui, pos2, vec2};

use crate::settings_theme::{OUTLINE_WIDTH, SMALL_HEIGHT, SMALL_RADIUS};

/// The pairing code, in a field S, as tall as the button beside it.
const CODE_SIZE: f32 = 30.0;
const CODE_LETTER_SPACING: f32 = 0.12;
const CODE_MARGIN: f32 = 16.0;

/// The pairing code, in bold, in a field S that shows it.
pub(crate) fn pairing_code_field(ui: &mut Ui, pairing_code: &str) -> Response {
    let text_format = TextFormat {
        font_id: Typeface::bold(CODE_SIZE),
        color: TEXT,
        extra_letter_spacing: CODE_LETTER_SPACING * CODE_SIZE,
        ..TextFormat::default()
    };
    let layout_job = bidirectional_layout_job(ui.ctx(), pairing_code, text_format, f32::INFINITY, usize::MAX);
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(layout_job));
    let size = vec2(galley.size().x + 2.0 * CODE_MARGIN, SMALL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(SMALL_RADIUS),
        SURFACE,
        Stroke::new(OUTLINE_WIDTH, RAISED),
        StrokeKind::Inside,
    );
    painter.galley(pos2(rect.left() + CODE_MARGIN, rect.center().y - galley.size().y / 2.0), galley, TEXT);
    response
}

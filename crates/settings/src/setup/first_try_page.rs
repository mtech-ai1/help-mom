use cyrano_configuration::Shortcut;
use cyrano_configuration::ShortcutMode;
use cyrano_theme::{OUTLINE, RAISED, SECONDARY_TEXT, TEXT, Typeface, YELLOW};
use eframe::egui::{Align2, CornerRadius, Sense, Stroke, StrokeKind, Ui, vec2};

use crate::settings_theme::BODY_SIZE;
use crate::setup::centred_contents::centred_contents;
use crate::setup::setup_app::SetupApp;
use crate::text::{SettingsText, SetupWizardText};
use crate::widgets::{needs_fn_on_a_macbook, paint_text, shortcut_label, text_galley, text_label};

const KEY_CAP_SIZE: f32 = 112.0;
const KEY_CAP_PADDING: f32 = 24.0;
const KEY_CAP_BORDER: f32 = 3.0;
/// The key cap's thicker bottom edge, which makes it look pressable.
const KEY_CAP_BOTTOM_BORDER: f32 = 8.0;
const KEY_CAP_FONT_SIZE: f32 = 34.0;

impl SetupApp {
    /// The first try: the shortcut as a large key cap, how to use it, and
    /// what to ask, which the desktop app, already running with the saved
    /// configuration, answers by pointing at "Fine".
    ///
    /// Known limit: under Wayland it names the configured shortcut, though
    /// the user may have chosen another trigger in GNOME's dialog, which the
    /// page of its dialogs shows.
    pub(crate) fn first_try_page(&mut self, ui: &mut Ui, text: &SettingsText, setup_wizard_text: &SetupWizardText) {
        let label = shortcut_label(&self.saved_form.shortcut, Shortcut::DEFAULT, &text.preferences.special_key_names);
        let template = match self.saved_form.configuration_file.shortcut_mode.unwrap_or_default() {
            ShortcutMode::PushToTalk => setup_wizard_text.push_to_talk_template,
            ShortcutMode::PressTwice => setup_wizard_text.press_twice_template,
        };
        let instruction = format!("{} {}", template.replace("{shortcut}", &label), setup_wizard_text.ask);
        centred_contents(ui, |ui| {
            key_cap(ui, &label);
            text_label(ui, &instruction, Typeface::regular(19.0), SECONDARY_TEXT);
            text_label(ui, setup_wizard_text.first_request, Typeface::bold(22.0), TEXT);
            if needs_fn_on_a_macbook(&self.saved_form.shortcut, Shortcut::DEFAULT) {
                text_label(ui, setup_wizard_text.fn_hint, Typeface::regular(BODY_SIZE), OUTLINE);
            }
        });
    }
}

/// The shortcut on a large raised key, square unless its label needs more.
fn key_cap(ui: &mut Ui, label: &str) {
    let font_id = Typeface::bold(KEY_CAP_FONT_SIZE);
    let galley = text_galley(ui.painter(), label, font_id.clone(), TEXT, f32::INFINITY);
    let width = (galley.size().x + 2.0 * KEY_CAP_PADDING).max(KEY_CAP_SIZE).min(ui.available_width());
    let (rect, _) = ui.allocate_exact_size(vec2(width, KEY_CAP_SIZE), Sense::hover());
    let painter = ui.painter();
    let corner_radius = CornerRadius::same(20);
    // The bottom edge is the border's colour showing below the raised face.
    painter.rect_filled(rect, corner_radius, YELLOW);
    let face = rect.shrink2(vec2(KEY_CAP_BORDER, 0.0));
    let face = face.with_min_y(rect.top() + KEY_CAP_BORDER).with_max_y(rect.bottom() - KEY_CAP_BOTTOM_BORDER);
    painter.rect(face, CornerRadius::same(17), RAISED, Stroke::NONE, StrokeKind::Inside);
    paint_text(painter, face.center(), Align2::CENTER_CENTER, label, font_id, TEXT);
}

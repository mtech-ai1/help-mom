use cyrano_theme::{SECONDARY_TEXT, TEXT, Typeface, has_right_to_left_text};
use eframe::egui::text::LayoutJob;
use eframe::egui::{Align, FontId, Label, Layout, TextFormat, Ui};

use crate::MicrophonePermission;
use crate::pages::row_frame::{name_and_detail, row_frame};
use crate::permission::permissions_state::{MicrophoneTestState, PermissionsState};
use crate::settings_app::SettingsApp;
use crate::settings_theme::{BODY_SIZE, DETAIL_SIZE};
use crate::text::{PermissionsPageText, SettingsText};
use crate::widgets::{
    ButtonLook, StatusDisc, directed_layout, level_bars, numbered_instruction, one_line_label, settings_button,
    text_label, widget_layout_job,
};

/// The instructions start under the permission's name, past its row's
/// padding and its disc.
const INSTRUCTIONS_INDENT: f32 = 52.0;

impl SettingsApp {
    /// The microphone and screen recording, each in a row with the status
    /// disc of its state: the granted microphone shows its levels, and a
    /// missing permission comes with what grants it.
    pub(crate) fn permissions_page(&mut self, ui: &mut Ui, text: &SettingsText) {
        let Some(permissions_state) = &mut self.permissions else {
            return;
        };
        let permissions_text = text.permissions;
        permissions_state.request_screen_recording();
        ui.spacing_mut().item_spacing.y = 10.0;
        microphone_row(ui, permissions_state, permissions_text);
        if screen_recording_section(ui, permissions_state, permissions_text) {
            self.restart(ui.ctx());
        }
    }
}

fn microphone_row(ui: &mut Ui, permissions_state: &mut PermissionsState, permissions_text: &PermissionsPageText) {
    let context = ui.ctx().clone();
    let requesting = permissions_state.requesting_microphone();
    let microphone_permission = permissions_state.permissions.microphone();
    if microphone_permission == MicrophonePermission::Granted {
        permissions_state.start_microphone_test(&context);
    }
    let levels = permissions_state.microphone_test_levels(&context);
    let test_failed = matches!(permissions_state.microphone_test, Some(MicrophoneTestState::Failed));
    let (status_disc, status) = match microphone_permission {
        MicrophonePermission::Granted if test_failed => (StatusDisc::Failure, permissions_text.microphone_test_failed),
        MicrophonePermission::Granted => (StatusDisc::Success, permissions_text.microphone_granted),
        MicrophonePermission::Denied => (StatusDisc::Failure, permissions_text.microphone_denied),
        MicrophonePermission::NotAsked => (StatusDisc::Attention, permissions_text.microphone_not_asked),
    };
    row_frame(ui, |ui| {
        status_disc.show(ui);
        ui.with_layout(directed_layout(ui, Layout::right_to_left(Align::Center)), |ui| {
            match microphone_permission {
                MicrophonePermission::Granted => {
                    if let Some(levels) = &levels {
                        level_bars(ui, levels);
                    }
                }
                MicrophonePermission::Denied => {
                    let open_system_settings = permissions_text.open_system_settings;
                    if settings_button(ui, open_system_settings, ButtonLook::Secondary, true).clicked() {
                        permissions_state.permissions.open_microphone_settings();
                    }
                }
                MicrophonePermission::NotAsked => {
                    let allow_microphone = permissions_text.allow_microphone;
                    if settings_button(ui, allow_microphone, ButtonLook::Primary, !requesting).clicked() {
                        permissions_state.request_microphone(&context);
                    }
                }
            }
            permission_name_and_status(ui, permissions_text.microphone, status);
        });
    });
}

/// Returns whether the user asked to restart.
fn screen_recording_section(
    ui: &mut Ui,
    permissions_state: &mut PermissionsState,
    permissions_text: &PermissionsPageText,
) -> bool {
    let (status_disc, status) = if permissions_state.screen_recording {
        (StatusDisc::Success, permissions_text.screen_recording_granted)
    } else {
        (StatusDisc::Failure, permissions_text.screen_recording_denied)
    };
    row_frame(ui, |ui| {
        status_disc.show(ui);
        permission_name_and_status(ui, permissions_text.screen_recording, status);
    });
    if permissions_state.screen_recording {
        return false;
    }
    ui.add_space(6.0);
    let mut restart_requested = false;
    ui.horizontal(|ui| {
        ui.add_space(INSTRUCTIONS_INDENT);
        ui.with_layout(directed_layout(ui, Layout::top_down(Align::Min)), |ui| {
            ui.spacing_mut().item_spacing.y = 18.0;
            // The next thing to do is the primary button: opening the
            // system's settings, then, once they are open, restarting.
            let opened = permissions_state.system_settings_opened;
            numbered_instruction(ui, 1, |ui| {
                place_instruction(ui, permissions_text);
                let button_look = if opened { ButtonLook::Secondary } else { ButtonLook::Primary };
                if settings_button(ui, permissions_text.open_system_settings, button_look, true).clicked() {
                    permissions_state.permissions.open_screen_recording_settings();
                    permissions_state.system_settings_opened = true;
                }
            });
            numbered_instruction(ui, 2, |ui| {
                text_label(ui, permissions_text.then_restart, Typeface::regular(BODY_SIZE), TEXT);
                let button_look = if opened { ButtonLook::Primary } else { ButtonLook::Secondary };
                restart_requested = settings_button(ui, permissions_text.restart, button_look, true).clicked();
            });
        });
    });
    restart_requested
}

/// Where to switch Cyrano on: the sentence and, after it, the place in the
/// system's settings, in bold. The bidirectional layout writes a text in one
/// font, so a sentence with right-to-left letters has its place as it is.
fn place_instruction(ui: &mut Ui, permissions_text: &PermissionsPageText) {
    let (sentence, place) = (permissions_text.switch_on_in, permissions_text.screen_recording_place);
    let layout_job = if has_right_to_left_text(sentence) || has_right_to_left_text(place) {
        let instruction = format!("{sentence} {place}");
        widget_layout_job(ui, &instruction, Typeface::regular(BODY_SIZE), TEXT, ui.available_width())
    } else {
        let mut layout_job = LayoutJob::default();
        let format = |font_id: FontId| TextFormat { font_id, color: TEXT, ..TextFormat::default() };
        layout_job.append(sentence, 0.0, format(Typeface::regular(BODY_SIZE)));
        layout_job.append(place, 6.0, format(Typeface::bold(BODY_SIZE)));
        layout_job
    };
    ui.add(Label::new(layout_job).wrap());
}

/// The permission's name and, under it, its state.
fn permission_name_and_status(ui: &mut Ui, name: &str, status: &str) {
    let detail_height = ui.fonts_mut(|fonts| fonts.row_height(&Typeface::regular(DETAIL_SIZE)));
    name_and_detail(ui, name, detail_height, |ui| {
        one_line_label(ui, status, Typeface::regular(DETAIL_SIZE), SECONDARY_TEXT);
    });
}

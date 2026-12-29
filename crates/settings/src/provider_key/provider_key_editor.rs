use cyrano_configuration::KeyedAiProvider;
use cyrano_theme::{GREEN, RAISED, RED};
use eframe::egui::{Align, Layout, Stroke, Ui};

use crate::ProviderKeyVerdict;
use crate::provider_key::provider_key_checker::{ProviderKeyChecker, ProviderKeyStatus};
use crate::provider_key::provider_key_field::ProviderKeyField;
use crate::settings_theme::OUTLINE_WIDTH;
use crate::text::{AiProviderPageText, TextFieldMenuText};
use crate::widgets::{
    FieldLook, FieldStart, StatusTone, directed_layout, hint_text, link, note, single_line_edit, single_line_writing,
    status_line, text_field_with_menu,
};

const STATUS_ROW_HEIGHT: f32 = 22.0;

/// The field of the provider key of `keyed_ai_provider`, outlined by whether
/// the provider accepts it, and below it what the check found and the link to
/// where the provider makes keys: the settings window's and the setup
/// wizard's. A keychain that could not be read leaves the key out.
pub(crate) fn provider_key_editor(
    ui: &mut Ui,
    provider_key_field: &mut ProviderKeyField,
    provider_key_checker: &mut ProviderKeyChecker,
    keyed_ai_provider: KeyedAiProvider,
    ai_provider_text: &AiProviderPageText,
    text_field_menu_text: &TextFieldMenuText,
    field_look: &FieldLook,
) {
    // How the provider's keys start, so that the user recognizes which key
    // goes here, and where the provider makes them.
    let (provider_key_hint, key_page_url) = match keyed_ai_provider {
        KeyedAiProvider::OpenAi => ("sk-…", "https://platform.openai.com/api-keys"),
        KeyedAiProvider::Gemini => ("AIza…", "https://aistudio.google.com/apikey"),
    };
    let Some(provider_key) = &mut provider_key_field.provider_key else {
        note(ui, ai_provider_text.provider_key_load_problem);
        return;
    };
    let provider_key_status = provider_key_checker.status(ui.ctx(), keyed_ai_provider, provider_key);
    let outline = match provider_key_status {
        ProviderKeyStatus::Checked(ProviderKeyVerdict::Accepted) => GREEN,
        ProviderKeyStatus::Checked(ProviderKeyVerdict::Refused) => RED,
        ProviderKeyStatus::Blank
        | ProviderKeyStatus::Checking
        | ProviderKeyStatus::Checked(ProviderKeyVerdict::Unknown) => RAISED,
    };
    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        widgets.inactive.bg_stroke = Stroke::new(OUTLINE_WIDTH, outline);
        if outline != RAISED {
            widgets.hovered.bg_stroke = Stroke::new(OUTLINE_WIDTH, outline);
        }
        let text_field_writing = single_line_writing(ui, field_look, FieldStart::Left, true);
        let hint = hint_text(ui, provider_key_hint, &text_field_writing.font_id);
        text_field_with_menu(
            ui,
            provider_key,
            |ui, text| single_line_edit(ui, text, field_look).hint_text(hint),
            &text_field_writing,
            text_field_menu_text,
        );
    });
    // As tall as the status's text, not as a control: a row takes its height
    // from the interaction size of the ui it starts in.
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = STATUS_ROW_HEIGHT;
        ui.horizontal(|ui| {
            match provider_key_status {
                ProviderKeyStatus::Blank => {}
                ProviderKeyStatus::Checking => {
                    status_line(ui, StatusTone::Pending, ai_provider_text.provider_key_checking);
                }
                ProviderKeyStatus::Checked(ProviderKeyVerdict::Accepted) => {
                    status_line(ui, StatusTone::Success, ai_provider_text.provider_key_accepted);
                }
                ProviderKeyStatus::Checked(ProviderKeyVerdict::Refused) => {
                    status_line(ui, StatusTone::Failure, ai_provider_text.provider_key_refused);
                }
                ProviderKeyStatus::Checked(ProviderKeyVerdict::Unknown) => {
                    status_line(ui, StatusTone::Info, ai_provider_text.provider_key_unknown);
                }
            }
            ui.with_layout(directed_layout(ui, Layout::right_to_left(Align::Center)), |ui| {
                link(ui, ai_provider_text.provider_key_help, key_page_url);
            });
        });
    });
}

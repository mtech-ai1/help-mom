use super::SettingsText;
use crate::text::{
    advanced_page_text, ai_provider_page_text, helpers_page_text, memory_page_text, permissions_page_text,
    preferences_page_text, provider_options_text, text_field_menu_text,
};

pub(super) const HEBREW: SettingsText = SettingsText {
    window_title: "הגדרות Cyrano",
    sidebar_version_template: "גרסה {version}",
    save: "שמירה",
    no_changes: "אין שינויים",
    changes_to_save: "יש שינויים שלא נשמרו",
    saved: "נשמר",
    not_saved: "לא נשמר:",
    invalid_shortcut: "קיצור המקשים אינו צירוף מקשים תקין.",
    no_autostart_entry: "אין רשומת הפעלה אוטומטית שמפעילה את Cyrano: התקינו אותו מהחבילה שלו.",
    // The arrows point the way the text runs.
    switch_on_in_login_items: "הפעילו את Cyrano בהגדרות המערכת ← כללי ← פריטי התחברות.",
    configuration_load_problem: "לא ניתן היה לקרוא את ההגדרות, ולכן הטופס ריק; שמירה תחליף אותן.",
    close: "סגירה",
    ai_provider: &ai_provider_page_text::HEBREW,
    provider_options: &provider_options_text::HEBREW,
    preferences: &preferences_page_text::HEBREW,
    memory: &memory_page_text::HEBREW,
    helpers: &helpers_page_text::HEBREW,
    permissions: &permissions_page_text::HEBREW,
    advanced: &advanced_page_text::HEBREW,
    text_field_menu: &text_field_menu_text::HEBREW,
};

use super::UserInterfaceText;
use crate::text::remote_support_session_text;
use cyrano_ai_support_session::{Language, next_button_label};
use cyrano_theme::LayoutDirection;

// The user's gender is unknown: the instructions address them in the plural
// imperative, which shows none, and the buttons name their action with a noun
// or an infinitive, as Hebrew software does. Cyrano speaks of himself in the
// masculine.
pub(super) const HEBREW: UserInterfaceText = UserInterfaceText {
    layout_direction: LayoutDirection::RightToLeft,
    panel_title: "Cyrano",
    overlay_title: "Cyrano (הדרכה)",
    tray_icon_title: "Cyrano",
    tray_icon_tooltip: "עזרה",
    tray_menu_start_ai_support_session: "בקשת עזרה",
    tray_menu_open_settings: "הגדרות",
    tray_menu_quit: "יציאה",
    tray_menu_install_update: "התקנת העדכון",
    cancel: "ביטול",
    close: "סגירה",
    retry: "לנסות שוב",
    // "לכם" would add nothing, and the singular would show a gender when
    // read aloud.
    listening_title: "איך אפשר לעזור?",
    listening_hint: "אני מקשיב",
    finished_speaking: "סיימתי",
    looking_title: "מסתכל על המסך…",
    checking_title: "בודק שוב את המסך…",
    transcribing: "רק רגע…",
    looking_lines: &["תנו לי לחשוב…", "אני מסתכל על המסך…", "רק רגע…"],
    checking_lines: &["רק רגע…", "בודק מה השתנה…"],
    still_looking: "רגע, אני עדיין מסתכל…",
    next: next_button_label(Language::Hebrew),
    likely_scam: "חשד להונאה",
    page_of_template: "{page} מתוך {page_count}",
    next_page: "המשך",
    first_page: "מההתחלה",
    done: "סיימנו!",
    not_heard: "לא הצלחתי לשמוע.",
    not_heard_hint: "בואו ננסה שוב: דברו לאט, קרוב למחשב.",
    cannot_help: "בזה אני לא יכול לעזור.",
    cannot_help_hint: "נסו לשאול אותי בדרך אחרת.",
    problem: "משהו השתבש.",
    problem_hint: "נסו שוב בעוד רגע.",
    screen_not_shared: "אני לא רואה את המסך",
    screen_not_shared_hint: "כדי לעזור, אני צריך לראות אותו. לחצו על ״לנסות שוב״ ואז על ״שיתוף״.",
    other_screen_shared: "אני רואה את המסך השני",
    other_screen_shared_hint: "לחצו על ״לנסות שוב״, בחרו את המסך שבו אני נמצא ולחצו על ״שיתוף״.",
    allowance_exhausted: "המכסה של החודש נגמרה.",
    allowance_exhausted_hint: "אוכל לעזור שוב בחודש הבא.",
    desktop_app_outdated: "הגרסה הזו של Cyrano כבר לא פועלת.",
    desktop_app_outdated_hint: "הורידו את הגרסה החדשה מהאתר cyrano.help.",
    update_offer_title: "גרסה חדשה של Cyrano מוכנה",
    install_update: "להתקין עכשיו",
    postpone_update: "אחר כך",
    signed_out: "צריך להתחבר מחדש.",
    signed_out_hint: "לחצו על הסמל של Cyrano, אחר כך על ״הגדרות״, והתחברו.",
    no_plan: "לחשבון שלכם אין תוכנית.",
    no_plan_hint: "לחצו על הסמל של Cyrano, אחר כך על ״הגדרות״, והקלידו קוד הזמנה.",
    conversation_expired: "עבר יותר מדי זמן.",
    conversation_expired_hint: "לחצו על ״סגירה״ ושאלו אותי שוב.",
    provider_key_refused: "ספק ה-AI דחה את המפתח שלכם.",
    provider_key_refused_hint: "בדקו את המפתח בהגדרות של Cyrano, ואת היתרה שלכם אצל הספק.",
    reasoning_level_refused: "ספק ה-AI דחה את רמת החשיבה.",
    reasoning_level_refused_hint: "בחרו רמה אחרת בהגדרות של Cyrano, תחת ספק AI › אפשרויות מתקדמות › חשיבה.",
    remote_support_session: &remote_support_session_text::HEBREW,
};

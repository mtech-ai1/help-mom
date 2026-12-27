use super::SpokenText;

// The user's gender is unknown: every word that addresses them is in the
// plural, which shows none. Cyrano speaks of himself in the masculine.
pub(super) const HEBREW: SpokenText = SpokenText {
    not_heard: "לא הצלחתי לשמוע. בואו ננסה שוב: דברו לאט, קרוב למחשב.",
    still_looking: "רק רגע, אני עדיין מסתכל על המסך: חכו לתשובה שלי.",
    cannot_help: "בזה אני לא יכול לעזור. נסו לשאול אותי בדרך אחרת.",
    done: "סיימנו!",
    caution_warning: "שימו לב.",
    manual_step_next_hint_template: "כשתסיימו, לחצו על {next_button_label}.",
    click_step_next_hint_template: "אחרי שלחצתם, לחצו על הכפתור {next_button_label} שלי.",
    one_suggested_action_template: "{label}?",
    two_suggested_actions_template: "{first}, או {second}?",
    allowance_exhausted: "המכסה של החודש נגמרה. אוכל לעזור שוב בחודש הבא.",
    desktop_app_outdated: "הגרסה הזו של Cyrano כבר לא פועלת. הורידו את הגרסה החדשה מהאתר cyrano.help.",
    signed_out: "צריך להתחבר מחדש, בהגדרות של Cyrano.",
    no_plan: "לחשבון שלכם אין תוכנית. הקלידו קוד הזמנה בהגדרות של Cyrano.",
    conversation_expired: "עבר יותר מדי זמן. שאלו אותי שוב, בבקשה.",
    provider_key_refused: "ספק ה-AI דחה את המפתח שלכם. בדקו אותו בהגדרות של Cyrano.",
    reasoning_level_refused: "ספק ה-AI לא מקבל את רמת החשיבה שנבחרה למודל הזה. בחרו רמה אחרת בהגדרות של Cyrano.",
    screen_not_shared: "אני לא רואה את המסך. כדי לעזור, אני צריך לראות אותו: נסו שוב ושתפו אותו.",
    other_screen_shared: "אני רואה את המסך השני. נסו שוב ובחרו את המסך שבו אני נמצא.",
    other: "משהו השתבש. נסו שוב בעוד רגע.",
};

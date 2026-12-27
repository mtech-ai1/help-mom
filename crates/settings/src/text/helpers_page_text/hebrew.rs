use super::{HelpersPageText, month_name};
use crate::helpers::key_received_date::KeyReceivedDate;

// A helper's gender is unknown, and a Hebrew verb shows its subject's in every
// tense: the helpers are spoken of in the plural, and no sentence has one
// helper as the subject of a verb.
pub(crate) const HEBREW: HelpersPageText = HelpersPageText {
    title: "תמיכה מרחוק",
    introduction: "העוזרים שלכם הם אנשים שאתם סומכים עליהם. בתמיכה מרחוק הם רואים את המסך שלכם, מדברים איתכם \
                   ומראים לכם איפה ללחוץ.",
    your_profile: "כך העוזרים רואים אתכם",
    your_name_hint: "מה השם שלכם?",
    name_needed: "קודם כתבו את השם שלכם ושמרו אותו: העוזרים שלכם רואים אותו.",
    your_profile_save_failed: "לא ניתן לשמור את השם שלכם.",
    your_helpers: "העוזרים שלכם",
    add_helper: "הוספת עוזר",
    name_hint: "מה השם?",
    choose_photo: "בחירת תמונה",
    change_photo: "החלפת התמונה",
    pictures: "תמונות",
    generate_pairing_code: "יצירת קוד",
    save: "שמירה",
    cancel: "ביטול",
    close: "סגירה",
    no_key_yet: "עדיין אין מפתח",
    waiting: "בהמתנה",
    pairing_instruction_template: "על {name} לפתוח את {address} ולהקליד את הקוד הזה. \
                                   הקוד תקף ל-10 דקות ופועל פעם אחת בלבד. \
                                   מסרו אותו רק למי שאתם מכירים וסומכים עליו, ולעולם לא למי שהתקשר אליכם.",
    key_received: "המפתח התקבל",
    edit_template: "עריכה: {name}",
    remove_template: "הסרה: {name}",
    photo_unreadable: "אי אפשר להשתמש בתמונה הזו. בחרו תמונה אחרת.",
    save_failed: "לא ניתן לשמור את העוזר.",
    pairing_failed: "לא הצלחתי ליצור את הקוד. נסו שוב בעוד כמה דקות.",
    pairing_expired: "הקוד כבר לא תקף. צרו קוד חדש.",
    wrong_pairing_code: "הקוד שהוקלד לא התאים, או שהחיבור נקטע. צרו קוד חדש.",
    remove_failed: "לא ניתן להסיר את העוזר.",
    load_problem: "לא ניתן לקרוא את רשימת העוזרים.",
    key_since: hebrew_key_since,
};

const HEBREW_MONTHS: [&str; 12] =
    ["ינואר", "פברואר", "מרץ", "אפריל", "מאי", "יוני", "יולי", "אוגוסט", "ספטמבר", "אוקטובר", "נובמבר", "דצמבר"];

/// A date joins the month to its day with the prefix "ב".
fn hebrew_key_since(key_received_date: KeyReceivedDate, show_year: bool) -> String {
    let month = month_name(&HEBREW_MONTHS, key_received_date);
    let year = if show_year { format!(" {}", key_received_date.year) } else { String::new() };
    format!("יש מפתח מאז {} ב{month}{year}", key_received_date.day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hebrew_joins_the_month_to_its_day_with_a_prefix() {
        // Exercise
        let key_since = hebrew_key_since(KeyReceivedDate { year: 2025, month: 3, day: 8 }, false);

        // Verify
        assert_eq!(key_since, "יש מפתח מאז 8 במרץ");
    }

    #[test]
    fn hebrew_puts_the_year_after_the_month_when_it_shows() {
        // Exercise
        let key_since = hebrew_key_since(KeyReceivedDate { year: 2025, month: 12, day: 8 }, true);

        // Verify
        assert_eq!(key_since, "יש מפתח מאז 8 בדצמבר 2025");
    }
}

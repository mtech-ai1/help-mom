use cyrano_memory::AiSupportSessionAge;

use super::MemoryPageText;

pub(crate) const HEBREW: MemoryPageText = MemoryPageText {
    title: "זיכרון",
    description: "\u{200f}Cyrano זוכר לזמן קצר את הבקשות האחרונות שלכם, כדי להבין אתכם טוב יותר בפעם הבאה. הזיכרונות \
                  נשארים במחשב הזה: רק ה-AI קורא אותם, כשאתם מבקשים ממנו עזרה.",
    memory_period_label: "לזכור למשך",
    one_day: "יום אחד",
    seven_days: "7 ימים",
    thirty_days: "30 יום",
    never: "אף פעם",
    contents_label: "מה הוא זוכר",
    nothing_remembered: "\u{200f}Cyrano לא זוכר דבר.",
    forget_everything: "לשכוח הכול",
    forget_question: "\u{200f}Cyrano ישכח את כל מה שהוא זוכר. אי אפשר לבטל את הפעולה הזו.",
    confirm_forget: "כן, לשכוח הכול",
    cancel: "ביטול",
    load_problem: "לא ניתן היה לקרוא את מה ש-Cyrano זוכר.",
    forget_problem: "לא הכול נשכח. נסו שוב.",
    ai_support_session_age: hebrew_ai_support_session_age,
    ending_done: "הושלם",
    ending_unfinished: "לא הושלם",
    ending_could_not_help: "לא הצלחתי לעזור",
    request_quotes: ("״", "״"),
};

/// One of a unit takes no number, and two hours and two days take the dual,
/// one word.
fn hebrew_ai_support_session_age(ai_support_session_age: AiSupportSessionAge) -> String {
    match ai_support_session_age {
        AiSupportSessionAge::JustNow => "ממש עכשיו".to_string(),
        AiSupportSessionAge::Minutes(1) => "לפני דקה".to_string(),
        AiSupportSessionAge::Minutes(minutes) => format!("לפני {minutes} דקות"),
        AiSupportSessionAge::Hours(1) => "לפני שעה".to_string(),
        AiSupportSessionAge::Hours(2) => "לפני שעתיים".to_string(),
        AiSupportSessionAge::Hours(hours) => format!("לפני {hours} שעות"),
        AiSupportSessionAge::Yesterday => "אתמול".to_string(),
        AiSupportSessionAge::Days(2) => "לפני יומיים".to_string(),
        AiSupportSessionAge::Days(days) => format!("לפני {days} ימים"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hebrew_counts_one_hour_without_a_number_and_two_hours_in_the_dual() {
        // Exercise
        let ai_support_session_ages: Vec<String> =
            [1, 2, 3].map(|hours| hebrew_ai_support_session_age(AiSupportSessionAge::Hours(hours))).to_vec();

        // Verify
        assert_eq!(ai_support_session_ages, ["לפני שעה", "לפני שעתיים", "לפני 3 שעות"]);
    }
}

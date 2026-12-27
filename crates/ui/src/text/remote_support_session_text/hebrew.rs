use super::RemoteSupportSessionText;

// The helper's gender is unknown, and a Hebrew verb shows its subject's in the
// present, the past and the future alike: no sentence has the helper as the
// subject of a verb but of "רואה", written the same for both. The name
// follows a separate word, since a prefix would need a hyphen before a name
// in Latin letters.
pub(crate) const HEBREW: RemoteSupportSessionText = RemoteSupportSessionText {
    remote_support: "תמיכה מרחוק",
    not_connected_title: "אני לא מצליח להתחבר",
    not_connected_hint_template: "הרשת לא מאפשרת את החיבור. אפשר לנסות שיחה נוספת עם {name} בעוד כמה דקות.",
    sees_screen: "המסך והקול שלכם משותפים",
    ended_title: "התמיכה מרחוק הסתיימה",
    ended_hint_template: "{name} כבר לא רואה את המסך שלכם.",
    end: "סיום",
    microphone_on: "המיקרופון פועל",
    microphone_off: "המיקרופון כבוי",
    helper_call_title_template: "שיחה מאת {name}",
    helper_call_hint_template: "אם תענו, המסך שלכם ישותף עם {name} ותוכלו לדבר.",
    missed_call_title_template: "שיחה שלא נענתה: {name}",
    missed_call_hint_template: "אם עדיין צריך עזרה, התקשרו בטלפון אל {name}.",
    decline: "לדחות",
    answer: "לענות",
};

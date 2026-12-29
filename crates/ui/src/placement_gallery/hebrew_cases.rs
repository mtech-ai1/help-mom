use cyrano_ai_support_session::{
    CautionLevel, ClickStep, Indication, Language, Phase, PixelRect, Request, State, SuggestedAction, Voice,
};
use eframe::egui::{Vec2, vec2};

use crate::placement_gallery::GalleryCase;

/// A 13-inch laptop's display, in points.
const LAPTOP_SCREEN: Vec2 = vec2(1440.0, 900.0);
/// A button left of the middle, with room for the panel on every side.
const BUTTON: PixelRect = PixelRect { x: 360.0, y: 380.0, width: 160.0, height: 44.0 };
/// An email in the middle of a browser's window.
const EMAIL: PixelRect = PixelRect { x: 330.0, y: 180.0, width: 760.0, height: 520.0 };

/// The cases of the panel in Hebrew, which runs from right to left: its
/// texts, with the Latin names and the numbers that they quote, and what the
/// canvas draws on the left, on the right.
pub(crate) fn hebrew_cases() -> Vec<GalleryCase> {
    vec![
        GalleryCase {
            name: "hebrew-listening",
            description: "In Hebrew, the listening panel while the request is written out",
            screen_size: LAPTOP_SCREEN,
            state: state(Phase::Listening {
                levels: vec![0.02, 0.05, 0.09, 0.04, 0.07, 0.01, 0.06, 0.03],
                transcript: "איך מצרפים תמונה למייל ב-Gmail?".to_string(),
            }),
            language: Language::Hebrew,
        },
        GalleryCase {
            name: "hebrew-looking",
            description: "In Hebrew, the looking panel with the request it quotes",
            screen_size: LAPTOP_SCREEN,
            state: state(Phase::Looking {
                request: request("איך מצרפים תמונה למייל ב-Gmail ושולחים אותה לנכדה שלי?"),
                told_to_wait: false,
            }),
            language: Language::Hebrew,
        },
        GalleryCase {
            name: "hebrew-step-confirm",
            description: "In Hebrew, a step of the Confirm level, with a Latin name in its instruction",
            screen_size: LAPTOP_SCREEN,
            state: state(Phase::ClickStep {
                number: 2,
                step: ClickStep {
                    instruction: "לחצו על הכפתור ״Empty Trash״".to_string(),
                    detail: Some("הפעולה מוחקת לצמיתות את כל 12 הקבצים שבסל המיחזור.".to_string()),
                    target: BUTTON,
                    recovery: false,
                    completes_request: true,
                    caution_level: Some(CautionLevel::Confirm),
                },
                ends_with_next_button: false,
            }),
            language: Language::Hebrew,
        },
        GalleryCase {
            name: "hebrew-indication-scam-two-actions",
            description: "In Hebrew, an indication of the Scam level about an email, with two suggested actions",
            screen_size: LAPTOP_SCREEN,
            state: state(Phase::Indication {
                indication: Indication {
                    text: "כמעט בטוח שזו הונאה".to_string(),
                    detail: Some(
                        "השולח מתחזה לחברת החשמל ודורש תשלום מיידי של 384.20 ₪ דרך קישור. אל תלחצו על הקישור \
                         ואל תמסרו פרטי אשראי."
                            .to_string(),
                    ),
                    target: EMAIL,
                    caution_level: Some(CautionLevel::Scam),
                    suggested_actions: vec![
                        SuggestedAction {
                            label: "איך מוחקים את המייל?".to_string(),
                            request: request("אני רוצה למחוק את המייל הזה"),
                            first_step: None,
                        },
                        SuggestedAction {
                            label: "ומה אם כבר שילמתי?".to_string(),
                            request: request("מה עושים אם כבר שילמתי?"),
                            first_step: None,
                        },
                    ],
                },
            }),
            language: Language::Hebrew,
        },
        GalleryCase {
            name: "hebrew-done",
            description: "In Hebrew, the panel of a request that is done, with its check",
            screen_size: LAPTOP_SCREEN,
            state: state(Phase::Done { message: Some("התמונה צורפה והמייל נשלח.".to_string()) }),
            language: Language::Hebrew,
        },
        GalleryCase {
            name: "hebrew-not-heard",
            description: "In Hebrew, the panel of a request that was not heard, with its pills",
            screen_size: LAPTOP_SCREEN,
            state: state(Phase::NotHeard),
            language: Language::Hebrew,
        },
    ]
}

fn state(phase: Phase) -> State {
    State { phase, voice: Voice::Silent, update_waiting: false }
}

fn request(text: &str) -> Request {
    // The requests above are not blank.
    Request::parse(text).expect("a request that is not blank")
}

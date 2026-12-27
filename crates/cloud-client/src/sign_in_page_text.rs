//! Everything the cloud client shows the user: the page the browser shows at
//! the end of a sign-in, in each language, addressing the user as the user
//! interface does.

use cyrano_cloud_protocol::Language;

mod english;
mod french;
mod german;
mod hebrew;
mod italian;
mod lithuanian;
mod polish;
mod portuguese;
mod spanish;

use english::ENGLISH;
use french::FRENCH;
use german::GERMAN;
use hebrew::HEBREW;
use italian::ITALIAN;
use lithuanian::LITHUANIAN;
use polish::POLISH;
use portuguese::PORTUGUESE;
use spanish::SPANISH;

/// The text of the browser's last page of a sign-in.
pub(crate) struct SignInPageText {
    pub(crate) signed_in_title: &'static str,
    pub(crate) signed_in_hint: &'static str,
    pub(crate) failed_title: &'static str,
    pub(crate) failed_hint: &'static str,
}

impl SignInPageText {
    pub(crate) fn of(language: Language) -> &'static SignInPageText {
        match language {
            Language::It => &ITALIAN,
            Language::En => &ENGLISH,
            Language::Lt => &LITHUANIAN,
            Language::Es => &SPANISH,
            Language::Fr => &FRENCH,
            Language::De => &GERMAN,
            Language::Pt => &PORTUGUESE,
            Language::Pl => &POLISH,
            Language::He => &HEBREW,
        }
    }

    /// The whole page, in `language`.
    pub(crate) fn page(&self, language: Language, signed_in: bool) -> String {
        let (title, hint) =
            if signed_in { (self.signed_in_title, self.signed_in_hint) } else { (self.failed_title, self.failed_hint) };
        let language_code = match language {
            Language::It => "it",
            Language::En => "en",
            Language::Lt => "lt",
            Language::Es => "es",
            Language::Fr => "fr",
            Language::De => "de",
            Language::Pt => "pt",
            Language::Pl => "pl",
            Language::He => "he",
        };
        // Which way the language is written, which the browser lays the page
        // out by: the language's code alone does not turn a page around.
        let text_direction = match language {
            Language::It
            | Language::En
            | Language::Lt
            | Language::Es
            | Language::Fr
            | Language::De
            | Language::Pt
            | Language::Pl => "ltr",
            Language::He => "rtl",
        };
        format!(
            "<!DOCTYPE html><html lang=\"{language_code}\" dir=\"{text_direction}\"><head><meta charset=\"utf-8\">\
             <title>Cyrano</title></head>\
             <body style=\"background:#111317;color:#F4F1E8;font-family:sans-serif;text-align:center;padding-top:20vh\">\
             <h1>{title}</h1><p style=\"font-size:1.3em\">{hint}</p></body></html>"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hebrew_page_is_laid_out_from_right_to_left() {
        // Exercise
        let page = SignInPageText::of(Language::He).page(Language::He, true);

        // Verify
        assert!(page.contains("<html lang=\"he\" dir=\"rtl\">"), "{page}");
    }

    #[test]
    fn the_english_page_is_laid_out_from_left_to_right() {
        // Exercise
        let page = SignInPageText::of(Language::En).page(Language::En, true);

        // Verify
        assert!(page.contains("<html lang=\"en\" dir=\"ltr\">"), "{page}");
    }
}

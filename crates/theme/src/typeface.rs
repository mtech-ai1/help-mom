use std::sync::Arc;

use eframe::egui::{Context, FontData, FontDefinitions, FontFamily, FontId};

/// The canvas's typeface, Atkinson Hyperlegible, made for readers with low
/// vision. It is under the SIL Open Font License, in `assets/fonts`.
const REGULAR_TTF: &[u8] = include_bytes!("../../../assets/fonts/AtkinsonHyperlegible-Regular.ttf");
const BOLD_TTF: &[u8] = include_bytes!("../../../assets/fonts/AtkinsonHyperlegible-Bold.ttf");
const REGULAR: &str = "Atkinson Hyperlegible";
const BOLD: &str = "Atkinson Hyperlegible Bold";
/// Atkinson Hyperlegible has no Hebrew letters: Alef writes them, a typeface
/// made for reading Hebrew on a screen. It is under the SIL Open Font License
/// too, in `assets/fonts`.
const HEBREW_REGULAR_TTF: &[u8] = include_bytes!("../../../assets/fonts/Alef-Regular.ttf");
const HEBREW_BOLD_TTF: &[u8] = include_bytes!("../../../assets/fonts/Alef-Bold.ttf");
const HEBREW_REGULAR: &str = "Alef";
const HEBREW_BOLD: &str = "Alef Bold";

/// The canvas's typeface, in its two weights, which the desktop app's windows and
/// the settings window write in.
pub struct Typeface;

impl Typeface {
    /// Makes Atkinson Hyperlegible the proportional font of `context`, and its
    /// bold the bold family, with Alef behind them for a Hebrew word in a
    /// text laid out as it is. The two right-to-left families are Alef first,
    /// for the runs of right-to-left text: the shaper writes from right to
    /// left a run of one font, so a run's spaces and punctuation must come
    /// from the font of its letters, and the Latin text beside it from
    /// another. egui's own fonts stay last for any character these lack.
    pub fn install(context: &Context) {
        let mut font_definitions = FontDefinitions::default();
        for (name, font) in [
            (REGULAR, REGULAR_TTF),
            (BOLD, BOLD_TTF),
            (HEBREW_REGULAR, HEBREW_REGULAR_TTF),
            (HEBREW_BOLD, HEBREW_BOLD_TTF),
        ] {
            font_definitions.font_data.insert(name.to_string(), Arc::new(FontData::from_static(font)));
        }
        let fallbacks = font_definitions.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
        let family_of = |fonts: [&str; 2]| fonts.into_iter().map(str::to_string).chain(fallbacks.clone()).collect();
        let families = [
            (FontFamily::Proportional, [REGULAR, HEBREW_REGULAR]),
            (FontFamily::Name(BOLD.into()), [BOLD, HEBREW_BOLD]),
            (FontFamily::Name(HEBREW_REGULAR.into()), [HEBREW_REGULAR, REGULAR]),
            (FontFamily::Name(HEBREW_BOLD.into()), [HEBREW_BOLD, BOLD]),
        ];
        for (family, fonts) in families {
            font_definitions.families.insert(family, family_of(fonts));
        }
        context.set_fonts(font_definitions);
    }

    /// The font that writes a run of right-to-left text beside text in
    /// `font_id`: the right-to-left family of the same weight and size.
    pub(crate) fn right_to_left(font_id: &FontId) -> FontId {
        let is_bold = font_id.family == FontFamily::Name(BOLD.into());
        let family_name = if is_bold { HEBREW_BOLD } else { HEBREW_REGULAR };
        FontId::new(font_id.size, FontFamily::Name(family_name.into()))
    }

    pub fn regular(size: f32) -> FontId {
        FontId::proportional(size)
    }

    pub fn bold(size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(BOLD.into()))
    }

    /// The height of a line of text of `size`: 1.15 times it for the titles
    /// of 30 and 36, 1.35 times for all text from 14 to 24.
    pub fn line_height(size: f32) -> f32 {
        let line_height_ratio = if size >= TITLE_SIZE { 1.15 } else { 1.35 };
        (size * line_height_ratio).round()
    }
}

/// The smallest of the titles' sizes, whose lines are tighter.
const TITLE_SIZE: f32 = 30.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bold_family_writes_text_in_the_bold_font() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);

        // Exercise
        let mut bold_width = 0.0;
        let mut regular_width = 0.0;
        context
            .run_ui(Default::default(), |ui| {
                let painter = ui.painter();
                bold_width =
                    painter.layout_no_wrap("Fatto!".to_string(), Typeface::bold(30.0), Default::default()).size().x;
                regular_width =
                    painter.layout_no_wrap("Fatto!".to_string(), Typeface::regular(30.0), Default::default()).size().x;
            })
            .drop_without_applying_deltas();

        // Verify
        assert!(bold_width > regular_width);
    }
}

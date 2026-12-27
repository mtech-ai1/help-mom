use std::sync::Arc;

use cyrano_theme::{bidirectional_layout_job, has_right_to_left_text};
use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use eframe::egui::{Align2, FontId, Galley, TextEdit, Ui};

/// How a text field writes its text, which the field's layout needs as much
/// as the field does: its font, where its text starts in it, and whether it
/// has one line or many.
pub(crate) struct TextFieldWriting {
    pub(crate) font_id: FontId,
    pub(crate) align: Align2,
    pub(crate) multiline: bool,
    /// A password shows a dot for each character, as egui masks it.
    pub(crate) password: bool,
}

impl TextFieldWriting {
    /// `text_edit` with this writing.
    pub(crate) fn applied_to<'text>(&self, text_edit: TextEdit<'text>) -> TextEdit<'text> {
        text_edit.font(self.font_id.clone()).align(self.align).password(self.password)
    }

    /// `text` laid out for the field in `ui`, wrapped at `wrap_width`, as
    /// egui lays out a field's text but through the bidirectional layout,
    /// which a text without a right-to-left letter comes out of exactly as
    /// from egui. Each paragraph with such a letter is laid out by itself:
    /// the bidirectional layout drops the spaces at a line's ends, and egui
    /// places the cursor by counting characters, so the paragraphs without
    /// one keep every character, and their cursor its place.
    pub(crate) fn galley(&self, ui: &Ui, text: &str, wrap_width: f32) -> Arc<Galley> {
        // As egui colours and spaces a field's text.
        let text_colour =
            ui.visuals().override_text_color.unwrap_or_else(|| ui.visuals().widgets.inactive.text_color());
        let line_height = ui.fonts_mut(|fonts| fonts.row_height(&self.font_id)) + ui.spacing().extra_text_line_spacing;
        let text_format =
            TextFormat { line_height: Some(line_height), ..TextFormat::simple(self.font_id.clone(), text_colour) };
        let wrap_width = if self.multiline { wrap_width } else { f32::INFINITY };
        let mut layout_job = LayoutJob {
            wrap: TextWrapping { max_width: wrap_width, ..TextWrapping::default() },
            break_on_newline: self.multiline,
            halign: self.align.x(),
            // Hiding the space just typed would keep the cursor still.
            keep_trailing_whitespace: true,
            ..LayoutJob::default()
        };
        for (paragraph_index, paragraph) in text.split('\n').enumerate() {
            if paragraph_index > 0 {
                layout_job.append("\n", 0.0, text_format.clone());
            }
            if has_right_to_left_text(paragraph) {
                let paragraph_layout_job =
                    bidirectional_layout_job(ui.ctx(), paragraph, text_format.clone(), wrap_width, usize::MAX);
                for layout_section in &paragraph_layout_job.sections {
                    let byte_range = layout_section.byte_range.start.0..layout_section.byte_range.end.0;
                    let section_text = &paragraph_layout_job.text[byte_range];
                    layout_job.append(section_text, layout_section.leading_space, layout_section.format.clone());
                }
            } else {
                layout_job.append(paragraph, 0.0, text_format.clone());
            }
        }
        ui.fonts_mut(|fonts| fonts.layout_job(layout_job))
    }
}

#[cfg(test)]
mod tests {
    use cyrano_theme::Typeface;
    use eframe::egui::Context;

    use super::*;

    /// The texts of the lines that the field of `text_field_writing` shows
    /// of `text`, wrapped at `wrap_width`.
    fn shown_lines(text_field_writing: &TextFieldWriting, text: &str, wrap_width: f32) -> Vec<String> {
        let context = Context::default();
        Typeface::install(&context);
        let mut shown_lines = Vec::new();
        context
            .run_ui(Default::default(), |ui| {
                let galley = text_field_writing.galley(ui, text, wrap_width);
                shown_lines = galley.rows.iter().map(|placed_row| placed_row.row.text()).collect();
            })
            .drop_without_applying_deltas();
        shown_lines
    }

    #[test]
    fn a_field_of_many_lines_keeps_every_character_of_a_paragraph_without_right_to_left_letters() {
        // Setup SUT
        let text_field_writing = TextFieldWriting {
            font_id: Typeface::regular(17.0),
            align: Align2::LEFT_TOP,
            multiline: true,
            password: false,
        };

        // Exercise
        let shown_lines = shown_lines(&text_field_writing, "  two  spaces \nשלום עולם", 400.0);

        // Verify
        assert_eq!(shown_lines.first().map(String::as_str), Some("  two  spaces "));
    }

    #[test]
    fn a_field_of_one_line_never_wraps_its_text() {
        // Setup SUT
        let text_field_writing = TextFieldWriting {
            font_id: Typeface::regular(17.0),
            align: Align2::LEFT_CENTER,
            multiline: false,
            password: false,
        };

        // Exercise
        let shown_lines = shown_lines(&text_field_writing, "a name far longer than its field שלום", 40.0);

        // Verify
        assert_eq!(shown_lines.len(), 1);
    }
}

use std::sync::Arc;

use cyrano_theme::{SECONDARY_TEXT, TEXT, Typeface, bidirectional_layout_job};
use eframe::egui::text::LayoutJob;
use eframe::egui::{Galley, TextFormat, Ui};

use crate::settings_theme::BODY_SIZE;
use crate::text::SUPPORT_APP_ADDRESS;

/// A run of the instruction, in its own look.
#[derive(Clone, Debug, PartialEq, Eq)]
enum InstructionSection {
    /// In the secondary text's grey.
    Sentence(String),
    /// The support app's address, in bold, in the text's white, so that it
    /// can be read out.
    Address,
}

/// The instruction that `template` makes for the helper named `name`, laid
/// out to wrap within `wrap_width`, lines 1.35 times its size apart.
pub(crate) fn pairing_instruction(ui: &Ui, template: &str, name: &str, wrap_width: f32) -> Arc<Galley> {
    let line_height = Some(Typeface::line_height(BODY_SIZE));
    let sentence_format = TextFormat {
        font_id: Typeface::regular(BODY_SIZE),
        color: SECONDARY_TEXT,
        line_height,
        ..TextFormat::default()
    };
    let address_format =
        TextFormat { font_id: Typeface::bold(BODY_SIZE), color: TEXT, line_height, ..TextFormat::default() };
    let instruction: String = instruction_sections(template, name)
        .into_iter()
        .map(|instruction_section| match instruction_section {
            InstructionSection::Sentence(sentence) => sentence,
            InstructionSection::Address => SUPPORT_APP_ADDRESS.to_string(),
        })
        .collect();
    let sentence_layout_job = bidirectional_layout_job(ui.ctx(), &instruction, sentence_format, wrap_width, usize::MAX);
    ui.painter().layout_job(with_address_in(sentence_layout_job, &address_format))
}

/// `sentence_layout_job` with the support app's address in `address_format`
/// wherever it is written. The address has only left-to-right letters, so
/// the bidirectional layout keeps it whole, in one section, at any place of
/// a line.
fn with_address_in(sentence_layout_job: LayoutJob, address_format: &TextFormat) -> LayoutJob {
    let mut layout_job = LayoutJob { text: String::new(), sections: Vec::new(), ..sentence_layout_job.clone() };
    for layout_section in &sentence_layout_job.sections {
        let byte_range = layout_section.byte_range.start.0..layout_section.byte_range.end.0;
        let section_text = &sentence_layout_job.text[byte_range];
        let mut leading_space = layout_section.leading_space;
        for (index, sentence) in section_text.split(SUPPORT_APP_ADDRESS).enumerate() {
            if index > 0 {
                layout_job.append(SUPPORT_APP_ADDRESS, leading_space, address_format.clone());
                leading_space = 0.0;
            }
            if !sentence.is_empty() || section_text.is_empty() {
                layout_job.append(sentence, leading_space, layout_section.format.clone());
                leading_space = 0.0;
            }
        }
    }
    layout_job
}

/// `template`'s runs, in the order its language writes them, with `name`
/// for `{name}`. A name is never read as a placeholder: it replaces
/// `{name}` only after the template is split at `{address}`.
fn instruction_sections(template: &str, name: &str) -> Vec<InstructionSection> {
    let mut instruction_sections = Vec::new();
    for (index, sentence) in template.split("{address}").enumerate() {
        if index > 0 {
            instruction_sections.push(InstructionSection::Address);
        }
        if !sentence.is_empty() {
            instruction_sections.push(InstructionSection::Sentence(sentence.replace("{name}", name)));
        }
    }
    instruction_sections
}

#[cfg(test)]
mod tests {
    use eframe::egui::Context;

    use super::*;

    #[test]
    fn a_hebrew_instruction_keeps_the_address_whole_in_its_bold_font() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);

        // Exercise
        let mut address_fonts = Vec::new();
        context
            .run_ui(Default::default(), |ui| {
                let instruction =
                    pairing_instruction(ui, "על {name} לפתוח את {address} ולהקליד את הקוד.", "דנה", 300.0);
                address_fonts = instruction
                    .job
                    .sections
                    .iter()
                    .filter(|layout_section| {
                        let byte_range = layout_section.byte_range.start.0..layout_section.byte_range.end.0;
                        &instruction.job.text[byte_range] == SUPPORT_APP_ADDRESS
                    })
                    .map(|layout_section| layout_section.format.font_id.clone())
                    .collect();
            })
            .drop_without_applying_deltas();

        // Verify
        assert_eq!(address_fonts, vec![Typeface::bold(BODY_SIZE)]);
    }

    #[test]
    fn the_instruction_puts_the_address_where_the_template_has_it() {
        // Exercise
        let instruction_sections = instruction_sections("{name} opens {address} and types this code.", "Laura");

        // Verify
        assert_eq!(
            instruction_sections,
            vec![
                InstructionSection::Sentence("Laura opens ".to_string()),
                InstructionSection::Address,
                InstructionSection::Sentence(" and types this code.".to_string()),
            ]
        );
    }

    #[test]
    fn the_instruction_of_a_template_that_starts_with_the_address_starts_with_it() {
        // Exercise
        let instruction_sections = instruction_sections("{address}: {name} types this code.", "Laura");

        // Verify
        assert_eq!(
            instruction_sections,
            vec![InstructionSection::Address, InstructionSection::Sentence(": Laura types this code.".to_string())]
        );
    }

    #[test]
    fn a_name_that_looks_like_the_address_placeholder_stays_a_name() {
        // Exercise
        let instruction_sections = instruction_sections("{name} opens {address}.", "{address}");

        // Verify
        assert_eq!(
            instruction_sections,
            vec![
                InstructionSection::Sentence("{address} opens ".to_string()),
                InstructionSection::Address,
                InstructionSection::Sentence(".".to_string()),
            ]
        );
    }
}

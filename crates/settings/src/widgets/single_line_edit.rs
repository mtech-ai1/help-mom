use cyrano_theme::{LayoutDirection, Typeface};
use eframe::egui::{Align2, Margin, TextEdit, Ui};

use crate::widgets::direction::directed_align;
use crate::widgets::field_look::FieldLook;
use crate::widgets::text_field_writing::TextFieldWriting;

/// Where a one-line text field's text starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FieldStart {
    /// At the field's left, in any language: a text always written from
    /// left to right, as a key, a code or a model's ID.
    Left,
    /// Where the window's lines start: a text in the user's language, as a
    /// name.
    WithTheWindow,
}

/// How a one-line text field as `field_look` says writes its text, a
/// `password` masked, from `field_start`.
pub(crate) fn single_line_writing(
    ui: &Ui,
    field_look: &FieldLook,
    field_start: FieldStart,
    password: bool,
) -> TextFieldWriting {
    let align = match field_start {
        FieldStart::Left => Align2::LEFT_CENTER,
        FieldStart::WithTheWindow => directed_align(ui, Align2::LEFT_CENTER),
    };
    TextFieldWriting { font_id: Typeface::regular(field_look.font_size), align, multiline: false, password }
}

/// A one-line text field as `field_look` says, across the width it is given.
pub(crate) fn single_line_edit<'text>(ui: &Ui, text: &'text mut String, field_look: &FieldLook) -> TextEdit<'text> {
    let horizontal_margins = (field_look.horizontal_margin, field_look.horizontal_margin);
    single_line_edit_with_margins(ui, text, field_look, horizontal_margins)
}

/// A one-line text field as `field_look` says, whose text stops `end_margin`
/// before the field's edge where the window's lines end, which leaves room
/// for a button inside it.
pub(crate) fn single_line_edit_with_end_room<'text>(
    ui: &Ui,
    text: &'text mut String,
    field_look: &FieldLook,
    end_margin: i8,
) -> TextEdit<'text> {
    let horizontal_margins = match LayoutDirection::of(ui.ctx()) {
        LayoutDirection::LeftToRight => (field_look.horizontal_margin, end_margin),
        LayoutDirection::RightToLeft => (end_margin, field_look.horizontal_margin),
    };
    single_line_edit_with_margins(ui, text, field_look, horizontal_margins)
}

/// A one-line text field as `field_look` says, with its `(left, right)`
/// margins.
fn single_line_edit_with_margins<'text>(
    ui: &Ui,
    text: &'text mut String,
    field_look: &FieldLook,
    (left, right): (i8, i8),
) -> TextEdit<'text> {
    let font_id = Typeface::regular(field_look.font_size);
    // egui sizes a text field by its text and margins, and takes only the
    // width of a minimum size: the margins make it as tall as the look says.
    let row_height = ui.fonts_mut(|fonts| fonts.row_height(&font_id));
    let vertical_margin = ((field_look.height - row_height) / 2.0).round().max(0.0) as i8;
    let margin = Margin { left, right, top: vertical_margin, bottom: vertical_margin };
    TextEdit::singleline(text).margin(margin).desired_width(f32::INFINITY)
}

//! The setup wizard's header and footer, around every page.

use cyrano_theme::{LayoutDirection, RAISED, TEXT, Typeface, YELLOW};
use eframe::egui::{
    Align, Color32, CornerRadius, Frame, Id, Label, Layout, Margin, Panel, Rect, Sense, Ui, Vec2, ViewportCommand,
    pos2, vec2,
};

use crate::settings_theme::NAME_SIZE;
use crate::setup::setup_app::SetupApp;
use crate::setup::setup_page::SetupPage;
use crate::sidebar_logo::SIDEBAR_LOGO_SIZE;
use crate::text::{SettingsText, SetupWizardText};
use crate::widgets::{
    ButtonLook, StatusTone, WidgetMirror, directed_layout, main_button, status_line, widget_layout_job,
};
use crate::window_chrome::close_control_look::CloseControlLook;
use crate::window_chrome::window_drag_area::window_drag_area;

const SEGMENT_SIZE: Vec2 = vec2(36.0, 6.0);
const SEGMENT_GAP: f32 = 6.0;
/// Between the close control and the header's contents beside it.
const HEADER_CLOSE_CONTROL_GAP: f32 = 16.0;
/// Between the window's edge and the logo, on a side without the close
/// control.
const LOGO_MARGIN: i8 = 18;

/// The header's margins: its contents stop clear of the close control, the
/// traffic lights in the top left corner or the close button in the top
/// right one. On the other side, the logo keeps its margin where the
/// window's lines start there, and else the progress ends in line with the
/// footer's buttons.
fn header_margin(close_control_look: CloseControlLook, layout_direction: LayoutDirection) -> Margin {
    let beside_close_control = (close_control_look.extent_from_edge() + HEADER_CLOSE_CONTROL_GAP) as i8;
    let (left, right) = match (close_control_look, layout_direction) {
        (CloseControlLook::Macos, LayoutDirection::LeftToRight) => (beside_close_control, FOOTER_HORIZONTAL_MARGIN),
        (CloseControlLook::Macos, LayoutDirection::RightToLeft) => (beside_close_control, LOGO_MARGIN),
        (CloseControlLook::Xfce, LayoutDirection::LeftToRight) => (LOGO_MARGIN, beside_close_control),
        (CloseControlLook::Xfce, LayoutDirection::RightToLeft) => (FOOTER_HORIZONTAL_MARGIN, beside_close_control),
    };
    Margin { left, right, top: 0, bottom: 0 }
}
/// Beside the footer's buttons.
pub(crate) const FOOTER_HORIZONTAL_MARGIN: i8 = 24;
pub(crate) const HEADER_HEIGHT: f32 = 72.0;
pub(crate) const FOOTER_HEIGHT: f32 = 84.0;
/// Around the page, between the header and the footer.
pub(crate) const PAGE_MARGIN: Margin = Margin { left: 64, right: 64, top: 28, bottom: 20 };

impl SetupApp {
    /// The header, across the window's top, within its margins.
    pub(crate) fn header_panel(&mut self, ui: &mut Ui, setup_wizard_text: &SetupWizardText) {
        let header_margin = header_margin(CloseControlLook::OF_SYSTEM, LayoutDirection::of(ui.ctx()));
        Panel::top("setup_header")
            .resizable(false)
            .show_separator_line(false)
            .exact_size(HEADER_HEIGHT)
            .frame(Frame::new().inner_margin(header_margin))
            .show(ui, |ui| self.header(ui, setup_wizard_text));
    }

    /// From where the window's lines start: the logo, the wizard's name, as
    /// large as the settings window's beside its logo, and, where they end,
    /// a segment for each part of the setup, yellow up to the current one.
    /// The close control is in the window's corner, outside it. Dragging it
    /// moves the window, which has no title bar.
    fn header(&mut self, ui: &mut Ui, setup_wizard_text: &SetupWizardText) {
        // The whole header, its margins included, as beside the traffic
        // lights.
        window_drag_area(ui, ui.clip_rect(), Id::unique("setup_header_drag"));
        let header_layout = directed_layout(ui, Layout::left_to_right(Align::Center));
        ui.allocate_ui_with_layout(ui.available_size_before_wrap(), header_layout, |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(SIDEBAR_LOGO_SIZE), Sense::hover());
            let whole_texture = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            ui.painter().image(self.logo.id(), logo_rect, whole_texture, Color32::WHITE);
            let title = widget_layout_job(ui, setup_wizard_text.title, Typeface::bold(NAME_SIZE), TEXT, f32::INFINITY);
            ui.add(Label::new(title).selectable(false));
            ui.with_layout(directed_layout(ui, Layout::right_to_left(Align::Center)), |ui| {
                let permission_pages = self.permission_pages();
                let progress_count = SetupPage::progress_count(permission_pages);
                let progress = self.page.progress(permission_pages);
                let width = progress_count as f32 * SEGMENT_SIZE.x + (progress_count - 1) as f32 * SEGMENT_GAP;
                let (rect, _) = ui.allocate_exact_size(vec2(width, SEGMENT_SIZE.y), Sense::hover());
                let widget_mirror = WidgetMirror::of(ui, rect);
                for index in 0..progress_count {
                    let left = rect.left() + index as f32 * (SEGMENT_SIZE.x + SEGMENT_GAP);
                    let segment = widget_mirror.rect(Rect::from_min_size(pos2(left, rect.top()), SEGMENT_SIZE));
                    let colour = if index < progress { YELLOW } else { RAISED };
                    ui.painter().rect_filled(segment, CornerRadius::same(3), colour);
                }
            });
        });
    }

    /// Where the window's lines start, "Indietro", unless on the first page;
    /// where they end, a failed save, and "Avanti", or "Fine" on the last
    /// page. `can_go_on` says whether "Avanti" is on.
    pub(crate) fn footer(
        &mut self,
        ui: &mut Ui,
        text: &SettingsText,
        setup_wizard_text: &SetupWizardText,
        can_go_on: bool,
    ) {
        let permission_pages = self.permission_pages();
        let footer_layout = directed_layout(ui, Layout::left_to_right(Align::Center));
        ui.allocate_ui_with_layout(ui.available_size_before_wrap(), footer_layout, |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            if let Some(previous_page) = self.page.back(permission_pages)
                && main_button(ui, setup_wizard_text.back, ButtonLook::Secondary, true).clicked()
            {
                self.page = previous_page;
                self.failed_save = None;
            }
            ui.with_layout(directed_layout(ui, Layout::right_to_left(Align::Center)), |ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                match self.page.next(permission_pages) {
                    Some(next_page) => {
                        if main_button(ui, setup_wizard_text.next, ButtonLook::Primary, can_go_on).clicked() {
                            self.go_on(next_page);
                        }
                    }
                    None if self.page == SetupPage::FirstTry => {
                        // The first try has no controls: everything was saved
                        // before it.
                        if main_button(ui, setup_wizard_text.finish, ButtonLook::Primary, true).clicked() {
                            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                        }
                    }
                    // Only the restart leaves the page that grants screen
                    // recording.
                    None => {
                        main_button(ui, setup_wizard_text.next, ButtonLook::Primary, false);
                    }
                }
                let failure_message =
                    self.failed_save.as_ref().and_then(|save_outcome| save_outcome.failure_message(text));
                if let Some(failure_message) = failure_message {
                    status_line(ui, StatusTone::Failure, &failure_message);
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_of_a_right_to_left_wizard_keeps_its_logo_clear_of_the_close_button_at_its_right() {
        // Exercise
        let header_margin = header_margin(CloseControlLook::Xfce, LayoutDirection::RightToLeft);

        // Verify
        let beside_close_control = CloseControlLook::Xfce.extent_from_edge() + HEADER_CLOSE_CONTROL_GAP;
        assert_eq!(f32::from(header_margin.right), beside_close_control);
    }

    #[test]
    fn the_progress_of_a_right_to_left_wizard_ends_in_line_with_the_footers_buttons() {
        // Exercise
        let header_margin = header_margin(CloseControlLook::Xfce, LayoutDirection::RightToLeft);

        // Verify
        assert_eq!(header_margin.left, FOOTER_HORIZONTAL_MARGIN);
    }
}

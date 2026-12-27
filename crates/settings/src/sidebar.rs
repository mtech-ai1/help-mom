use cyrano_theme::{LayoutDirection, RAISED, SECONDARY_TEXT, TEXT, Typeface, YELLOW, YELLOW_SELECTION};
use eframe::egui::{
    Color32, CornerRadius, CursorIcon, Frame, Id, Margin, Panel, Rect, Role, Sense, Stroke, StrokeKind, TextureHandle,
    Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::settings_app::SettingsApp;
use crate::settings_page::SettingsPage;
use crate::settings_theme::{BODY_SIZE, DETAIL_SIZE, NAME_SIZE, OUTLINE_WIDTH, SIDEBAR_WIDTH};
use crate::sidebar_logo::SIDEBAR_LOGO_SIZE;
use crate::text::SettingsText;
use crate::widgets::{WidgetMirror, focus_ring, text_galley};
use crate::window_chrome::close_control_look::CloseControlLook;
use crate::window_chrome::window_drag_area::window_drag_area;

/// The design system's sidebar row.
const ROW_HEIGHT: f32 = 44.0;
const ROW_RADIUS: u8 = 12;
const ROW_PADDING: f32 = 12.0;
const ICON_SIZE: f32 = 20.0;
const ICON_GAP: f32 = 10.0;
/// Between two rows.
const ROW_SPACING: f32 = 6.0;

/// Above the sidebar's header, which starts below the window's controls
/// when they take the corner above it: the traffic lights' top left one in
/// a window that runs from left to right, where the sidebar is at the left,
/// and the close button's top right one in a window that runs from right to
/// left.
fn sidebar_top_margin(close_control_look: CloseControlLook, layout_direction: LayoutDirection) -> i8 {
    match (close_control_look, layout_direction) {
        (CloseControlLook::Macos, LayoutDirection::LeftToRight)
        | (CloseControlLook::Xfce, LayoutDirection::RightToLeft) => 48,
        (CloseControlLook::Xfce, LayoutDirection::LeftToRight)
        | (CloseControlLook::Macos, LayoutDirection::RightToLeft) => 28,
    }
}

impl SettingsApp {
    /// The sidebar, on the side where the window's lines start, which moves
    /// the window when dragged from where no row is, and the line between it
    /// and the page. Returns the rectangle it takes.
    pub(crate) fn sidebar_panel(&mut self, ui: &mut Ui, text: &SettingsText) -> Rect {
        let layout_direction = LayoutDirection::of(ui.ctx());
        let sidebar_panel = match layout_direction {
            LayoutDirection::LeftToRight => Panel::left("sidebar"),
            LayoutDirection::RightToLeft => Panel::right("sidebar"),
        };
        let top_margin = sidebar_top_margin(CloseControlLook::OF_SYSTEM, layout_direction);
        let sidebar_rect = sidebar_panel
            .exact_size(SIDEBAR_WIDTH)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().inner_margin(Margin { left: 16, right: 16, top: top_margin, bottom: 24 }))
            .show(ui, |ui| {
                window_drag_area(ui, ui.clip_rect(), Id::unique("sidebar_drag"));
                self.sidebar(ui, text);
            })
            .response
            .rect;
        let page_edge = match layout_direction {
            LayoutDirection::LeftToRight => sidebar_rect.right(),
            LayoutDirection::RightToLeft => sidebar_rect.left(),
        };
        ui.painter().vline(page_edge, sidebar_rect.y_range(), Stroke::new(1.0, RAISED));
        sidebar_rect
    }

    /// The window's name and the desktop app's version, and a row for each
    /// page, which a click selects.
    fn sidebar(&mut self, ui: &mut Ui, text: &SettingsText) {
        let clicked_page = sidebar_contents(ui, &self.sidebar_logo, &self.pages(), self.selected_page, text);
        if let Some(page) = clicked_page
            && page != self.selected_page
        {
            self.selected_page = page;
            self.read_memory_again();
        }
    }

    /// The pages the window has: the permissions page only where there are
    /// permissions to grant.
    fn pages(&self) -> Vec<SettingsPage> {
        SettingsPage::ALL
            .into_iter()
            .filter(|page| *page != SettingsPage::Permissions || self.permissions.is_some())
            .collect()
    }
}

/// The window's name and the desktop app's version, and a row for each of
/// `pages`, that of `selected_page` selected. Returns the page whose row was
/// clicked.
fn sidebar_contents(
    ui: &mut Ui,
    sidebar_logo: &TextureHandle,
    pages: &[SettingsPage],
    selected_page: SettingsPage,
    text: &SettingsText,
) -> Option<SettingsPage> {
    // The settings window is built with the desktop app, at its version.
    let version_text = text.sidebar_version_template.replace("{version}", env!("CARGO_PKG_VERSION"));
    header(ui, sidebar_logo, &version_text);
    ui.add_space(28.0);
    ui.spacing_mut().item_spacing.y = ROW_SPACING;
    let mut clicked_page = None;
    for &page in pages {
        if sidebar_row(ui, page, page.title(text), page == selected_page) {
            clicked_page = Some(page);
        }
    }
    clicked_page
}

fn header(ui: &mut Ui, sidebar_logo: &TextureHandle, subtitle: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), SIDEBAR_LOGO_SIZE), Sense::hover());
    let painter = ui.painter();
    let widget_mirror = WidgetMirror::of(ui, rect);
    let logo_rect = Rect::from_center_size(
        pos2(rect.left() + 8.0 + SIDEBAR_LOGO_SIZE / 2.0, rect.center().y),
        Vec2::splat(SIDEBAR_LOGO_SIZE),
    );
    let whole_texture = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    painter.image(sidebar_logo.id(), widget_mirror.rect(logo_rect), whole_texture, Color32::WHITE);
    let text_left = logo_rect.right() + 12.0;
    let name_galley = text_galley(painter, "Cyrano", Typeface::bold(NAME_SIZE), TEXT, f32::INFINITY);
    let name_top_left = pos2(text_left, rect.center().y + 1.0 - name_galley.size().y);
    widget_mirror.paint_galley(painter, name_top_left, name_galley, TEXT);
    let subtitle_galley = text_galley(painter, subtitle, Typeface::regular(DETAIL_SIZE), SECONDARY_TEXT, f32::INFINITY);
    widget_mirror.paint_galley(painter, pos2(text_left, rect.center().y + 2.0), subtitle_galley, SECONDARY_TEXT);
}

/// The design system's sidebar row, its icon before its title, which returns
/// whether it was clicked.
/// Selected, it has the yellow border on the yellow selection, and stays so
/// under the pointer; otherwise the pointer gives it the raised fill. The
/// keyboard focus is the ring outside it.
fn sidebar_row(ui: &mut Ui, page: SettingsPage, title: &str, selected: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, title));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let corner_radius = CornerRadius::same(ROW_RADIUS);
    if response.has_focus() {
        focus_ring(ui.painter(), rect, ROW_RADIUS);
    }
    let painter = ui.painter();
    if selected {
        painter.rect(rect, corner_radius, YELLOW_SELECTION, Stroke::new(OUTLINE_WIDTH, YELLOW), StrokeKind::Inside);
    } else if response.hovered() {
        painter.rect_filled(rect, corner_radius, RAISED);
    }
    let icon_rect = Rect::from_center_size(
        pos2(rect.left() + ROW_PADDING + ICON_SIZE / 2.0, rect.center().y),
        Vec2::splat(ICON_SIZE),
    );
    let widget_mirror = WidgetMirror::of(ui, rect);
    page.icon().paint(painter, widget_mirror.rect(icon_rect), TEXT, 2.2);
    // A title too long for one line, as some Lithuanian ones, takes two.
    let title_left = icon_rect.right() + ICON_GAP;
    let title_width = rect.right() - ROW_PADDING - title_left;
    let title_galley = text_galley(painter, title, Typeface::regular(BODY_SIZE), TEXT, title_width);
    let title_position = pos2(title_left, rect.center().y - title_galley.size().y / 2.0);
    widget_mirror.paint_galley(painter, title_position, title_galley, TEXT);
    response.clicked()
}

#[cfg(test)]
mod tests {
    use cyrano_configuration::Language;
    use eframe::egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, ViewportCommand, ViewportId};

    use super::*;
    use crate::sidebar_logo::sidebar_logo;

    /// The window's sidebar, every page in it, the first selected, over a
    /// drag area that covers the window, as the settings window has it.
    struct SidebarWindow {
        context: Context,
        sidebar_logo: TextureHandle,
    }

    /// What one frame of the sidebar window gave.
    struct SidebarFrame {
        viewport_commands: Vec<ViewportCommand>,
        clicked_page: Option<SettingsPage>,
        /// Where the header and the rows lie.
        contents_rect: Rect,
    }

    impl SidebarWindow {
        fn new() -> SidebarWindow {
            let context = Context::default();
            let sidebar_logo = sidebar_logo(&context);
            SidebarWindow { context, sidebar_logo }
        }

        /// Runs a frame at `time`, in seconds, with `events`.
        fn frame(&self, time: f64, events: Vec<Event>) -> SidebarFrame {
            let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(240.0, 700.0));
            let raw_input =
                RawInput { screen_rect: Some(window_rect), time: Some(time), events, ..RawInput::default() };
            let mut clicked_page = None;
            let mut contents_rect = Rect::NOTHING;
            let mut full_output = self.context.run_ui(raw_input, |ui| {
                window_drag_area(ui, ui.max_rect(), Id::unique("sidebar_drag"));
                let text = SettingsText::of(Language::English);
                let contents = ui.scope(|ui| {
                    sidebar_contents(ui, &self.sidebar_logo, &SettingsPage::ALL, SettingsPage::default(), text)
                });
                clicked_page = contents.inner;
                contents_rect = contents.response.rect;
            });
            full_output.textures_delta.clear();
            let viewport_commands = full_output
                .viewport_output
                .get(&ViewportId::ROOT)
                .map(|viewport_output| viewport_output.commands.clone())
                .unwrap_or_default();
            SidebarFrame { viewport_commands, clicked_page, contents_rect }
        }
    }

    fn primary_button(position: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos: position, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    /// The middle of the row before the last, from the bottom of the
    /// sidebar's contents, which the last row ends.
    fn middle_of_the_row_before_the_last(contents_rect: Rect) -> Pos2 {
        pos2(contents_rect.center().x, contents_rect.bottom() - ROW_HEIGHT - ROW_SPACING - ROW_HEIGHT / 2.0)
    }

    #[test]
    fn the_sidebar_of_a_right_to_left_window_starts_below_the_close_button_at_its_right() {
        // Exercise
        let top_margins = (
            sidebar_top_margin(CloseControlLook::Xfce, LayoutDirection::RightToLeft),
            sidebar_top_margin(CloseControlLook::Xfce, LayoutDirection::LeftToRight),
        );

        // Verify
        assert!(top_margins.0 > top_margins.1, "{top_margins:?}");
    }

    #[test]
    fn a_click_on_a_sidebar_row_selects_its_page() {
        // Setup SUT
        let sidebar_window = SidebarWindow::new();
        let contents_rect = sidebar_window.frame(0.0, Vec::new()).contents_rect;

        // Exercise
        let row_middle = middle_of_the_row_before_the_last(contents_rect);
        sidebar_window.frame(0.1, vec![Event::PointerMoved(row_middle)]);
        sidebar_window.frame(0.2, vec![primary_button(row_middle, true)]);
        let released_frame = sidebar_window.frame(0.3, vec![primary_button(row_middle, false)]);

        // Verify
        assert_eq!(released_frame.clicked_page, Some(SettingsPage::ALL[SettingsPage::ALL.len() - 2]));
    }

    #[test]
    fn a_click_on_a_sidebar_row_does_not_move_the_window() {
        // Setup SUT
        let sidebar_window = SidebarWindow::new();
        let contents_rect = sidebar_window.frame(0.0, Vec::new()).contents_rect;

        // Exercise
        let row_middle = middle_of_the_row_before_the_last(contents_rect);
        let frames = [
            sidebar_window.frame(0.1, vec![Event::PointerMoved(row_middle)]),
            sidebar_window.frame(0.2, vec![primary_button(row_middle, true)]),
            sidebar_window.frame(0.3, vec![primary_button(row_middle, false)]),
        ];

        // Verify
        assert!(frames.iter().all(|frame| !frame.viewport_commands.contains(&ViewportCommand::StartDrag)));
    }

    #[test]
    fn a_drag_from_the_empty_sidebar_below_the_rows_moves_the_window() {
        // Setup SUT
        let sidebar_window = SidebarWindow::new();
        let contents_rect = sidebar_window.frame(0.0, Vec::new()).contents_rect;

        // Exercise
        let below_the_rows = contents_rect.center_bottom() + vec2(0.0, 40.0);
        sidebar_window.frame(0.1, vec![Event::PointerMoved(below_the_rows)]);
        let pressed_frame = sidebar_window.frame(0.2, vec![primary_button(below_the_rows, true)]);

        // Verify
        assert!(pressed_frame.viewport_commands.contains(&ViewportCommand::StartDrag));
    }

    #[test]
    fn a_drag_from_the_sidebars_logo_moves_the_window() {
        // Setup SUT
        let sidebar_window = SidebarWindow::new();
        let contents_rect = sidebar_window.frame(0.0, Vec::new()).contents_rect;

        // Exercise
        let on_the_logo = contents_rect.left_top() + vec2(8.0 + SIDEBAR_LOGO_SIZE / 2.0, SIDEBAR_LOGO_SIZE / 2.0);
        sidebar_window.frame(0.1, vec![Event::PointerMoved(on_the_logo)]);
        let pressed_frame = sidebar_window.frame(0.2, vec![primary_button(on_the_logo, true)]);

        // Verify
        assert!(pressed_frame.viewport_commands.contains(&ViewportCommand::StartDrag));
    }
}

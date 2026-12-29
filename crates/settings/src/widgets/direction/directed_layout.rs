use cyrano_theme::LayoutDirection;
use eframe::egui::{Align, Direction, Layout, Ui};

/// `layout`, written for a window that runs from left to right, as the
/// window of `ui` runs: mirrored when its layout direction is right to left,
/// so that what started at the left starts at the right.
///
/// egui's own `horizontal` rows follow the layout they are in, so they need
/// nothing; `Ui::vertical` always starts at the left, so a column goes
/// through here instead.
pub(crate) fn directed_layout(ui: &Ui, layout: Layout) -> Layout {
    match LayoutDirection::of(ui.ctx()) {
        LayoutDirection::LeftToRight => layout,
        LayoutDirection::RightToLeft => mirrored(layout),
    }
}

fn mirrored(layout: Layout) -> Layout {
    match layout.main_dir {
        Direction::LeftToRight => {
            Layout { main_dir: Direction::RightToLeft, main_align: opposite(layout.main_align), ..layout }
        }
        Direction::RightToLeft => {
            Layout { main_dir: Direction::LeftToRight, main_align: opposite(layout.main_align), ..layout }
        }
        Direction::TopDown | Direction::BottomUp => Layout { cross_align: opposite(layout.cross_align), ..layout },
    }
}

fn opposite(align: Align) -> Align {
    match align {
        Align::Min => Align::Max,
        Align::Center => Align::Center,
        Align::Max => Align::Min,
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Context;

    use super::*;

    /// `layout` as `directed_layout` gives it in a window of
    /// `layout_direction`.
    fn directed_in(layout_direction: LayoutDirection, layout: Layout) -> Layout {
        let context = Context::default();
        layout_direction.install(&context);
        let mut directed = layout;
        context.run_ui(Default::default(), |ui| directed = directed_layout(ui, layout)).drop_without_applying_deltas();
        directed
    }

    #[test]
    fn a_row_from_the_left_starts_from_the_right_in_a_right_to_left_window() {
        // Exercise
        let directed = directed_in(LayoutDirection::RightToLeft, Layout::left_to_right(Align::Center));

        // Verify
        assert_eq!(directed, Layout::right_to_left(Align::Center));
    }

    #[test]
    fn a_column_aligned_left_is_aligned_right_in_a_right_to_left_window() {
        // Exercise
        let directed = directed_in(LayoutDirection::RightToLeft, Layout::top_down(Align::Min));

        // Verify
        assert_eq!(directed, Layout::top_down(Align::Max));
    }

    #[test]
    fn a_centred_column_stays_centred_in_a_right_to_left_window() {
        // Exercise
        let directed = directed_in(LayoutDirection::RightToLeft, Layout::top_down(Align::Center));

        // Verify
        assert_eq!(directed, Layout::top_down(Align::Center));
    }

    #[test]
    fn a_layout_stays_as_written_in_a_left_to_right_window() {
        // Exercise
        let directed = directed_in(LayoutDirection::LeftToRight, Layout::right_to_left(Align::Center));

        // Verify
        assert_eq!(directed, Layout::right_to_left(Align::Center));
    }
}

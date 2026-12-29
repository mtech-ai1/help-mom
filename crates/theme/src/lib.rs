//! The design system's colours, its typeface, the application icon and the
//! portraits. The panel, the overlay and the settings window take them from
//! here, so that the desktop app and its settings look like one program.

mod app_icon;
mod bidirectional_layout_job;
mod has_right_to_left_text;
mod layout_direction;
mod line_ranges;
mod palette;
mod portrait;
mod typeface;
mod visual_pieces;

pub use app_icon::app_icon;
pub use bidirectional_layout_job::bidirectional_layout_job;
pub use has_right_to_left_text::has_right_to_left_text;
pub use layout_direction::LayoutDirection;
pub use palette::{
    GREEN, INK, OUTLINE, RAISED, RED, SECONDARY_TEXT, SURFACE, TEXT, YELLOW, YELLOW_HOVER, YELLOW_SELECTION,
};
pub use portrait::Portrait;
pub use typeface::Typeface;

//! What runs the window's layout from right to left in a language written
//! so. egui lays everything out from left to right, and the code places
//! everything as the canvas draws it, from left to right; each layout and
//! each widget that paints itself goes through here, which mirrors it when
//! the window's layout direction is right to left.
//!
//! The window is not painted from left to right and then mirrored as a
//! whole, as the panel is: its text fields, menus and scroll areas are
//! egui's own widgets, which take the pointer where they are laid out, and a
//! mirrored text field would put its cursor and its selection on the wrong
//! letters.

mod directed_align;
mod directed_layout;
mod mirror_painted_shapes;
mod widget_mirror;

pub(crate) use directed_align::directed_align;
pub(crate) use directed_layout::directed_layout;
pub(crate) use mirror_painted_shapes::{mirror_painted_shapes, next_shape};
pub(crate) use widget_mirror::WidgetMirror;

//! How the window lays out every text it shows: through the theme's
//! bidirectional layout, as egui alone writes a Hebrew sentence with its
//! words in the wrong order. A text without a right-to-left letter is laid
//! out exactly as egui does.

mod hover_text;
mod link;
mod paint_text;
mod text_galley;
mod text_label;
mod text_layout_job;
mod widget_text;

pub(crate) use hover_text::hover_text;
pub(crate) use link::link;
pub(crate) use paint_text::paint_text;
pub(crate) use text_galley::text_galley;
pub(crate) use text_label::{one_line_label, text_label};
pub(crate) use text_layout_job::text_layout_job;
pub(crate) use widget_text::{hint_text, widget_layout_job, widget_text};
